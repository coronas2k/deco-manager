import { type Accessor, createEffect, createSignal } from "solid-js"
import type { ChangeAction } from "~/bindings/ChangeAction"
import type { Setting } from "~/bindings/Setting"
import type { SettingsState } from "~/bindings/SettingsState"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { applyChange, changeSetting, clearChange, settingState } from "~/lib/backend"
import { type Spot, spotOf } from "~/lib/changes"

/** Something to say at one spot. */
type Remark = { spot: Spot; text: string }

/** Everything of the router that can be changed. One change at a time, so all pages share this. */
export function createSettings(snapshot: Accessor<UiSnapshot>) {
  const [state, setState] = createSignal<SettingsState | null>(null)
  /** What the user pressed, until the answer to that press. */
  const [pressed, setPressed] = createSignal<Spot | null>(null)
  const [problem, setProblem] = createSignal<Remark | null>(null)
  const [done, setDone] = createSignal<Remark | null>(null)

  const one = (setting: Setting) => state()?.settings.find((it) => it.setting === setting)

  let asked = 0
  let shown = 0
  const refresh = async () => {
    const mine = ++asked
    const next = await settingState()
    // Only an older answer is dropped. Whoever pressed a switch waits for this one: when
    // it was dropped for a later question, the switch went back until that was answered.
    if (mine < shown) return
    shown = mine
    const waited = pressed() !== null || state()?.change?.stage === "checking"
    setState(next)
    const change = next.change
    if (waited && change?.stage === "done") setDone({ spot: spotOf(change), text: change.text })
  }
  // Something new can only be known when a new snapshot arrives. Without an answer
  // the page keeps what it knows, and the banner tells about the connection.
  createEffect(snapshot, () => void refresh().catch(() => {}))

  /** True when the command was taken. The result of a change comes later. */
  const run = async (spot: Spot, command: () => Promise<void>) => {
    setProblem(null)
    setDone(null)
    let taken = true
    const failed = (error: unknown) => {
      taken = false
      setProblem({ spot, text: String(error) })
    }
    await command().catch(failed)
    await refresh().catch(failed)
    return taken
  }
  /** One press sends at most one change, with what is on the screen. */
  const send = async (spot: Spot, command: () => Promise<void>) => {
    if (pressed() !== null) return false
    setPressed(spot)
    const taken = await run(spot, command)
    setPressed(null)
    return taken
  }
  const press = (setting: Setting, on: boolean) => send(setting, () => changeSetting(setting, on, one(setting)?.reply ?? ""))
  const apply = (spot: Spot, action: ChangeAction, seen: string) => send(spot, () => applyChange({ action, seen }))
  /** The user has looked at what the unclear change is about. */
  const checked = (spot: Spot, sinceMs: number) => run(spot, () => clearChange(sinceMs))

  return { state, one, change: () => state()?.change ?? null, pressed, problem, done, press, apply, checked }
}
