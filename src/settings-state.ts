import { type Accessor, createEffect, createSignal } from "solid-js"
import type { Setting } from "~/bindings/Setting"
import type { SettingsState } from "~/bindings/SettingsState"
import type { UiSnapshot } from "~/bindings/UiSnapshot"
import { changeSetting, clearChange, settingState } from "~/lib/backend"

/** Something to say on the row of one setting. */
type Remark = { setting: Setting; text: string }

/** The router settings with a switch. One change at a time, so all rows share this. */
export function createSettings(snapshot: Accessor<UiSnapshot>) {
  const [state, setState] = createSignal<SettingsState | null>(null)
  /** Where the user put a switch, until the answer to that press. */
  const [pressed, setPressed] = createSignal<{ setting: Setting; on: boolean } | null>(null)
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
    if (waited && change?.stage === "done") setDone({ setting: change.setting, text: change.text })
  }
  // Something new can only be known when a new snapshot arrives. Without an answer
  // the page keeps what it knows, and the banner tells about the connection.
  createEffect(snapshot, () => void refresh().catch(() => {}))

  const run = async (setting: Setting, command: () => Promise<void>) => {
    setProblem(null)
    setDone(null)
    const failed = (error: unknown) => setProblem({ setting, text: String(error) })
    await command().catch(failed)
    await refresh().catch(failed)
  }
  /** One press sends at most one change, with the answer that is on the screen. */
  const press = async (setting: Setting, on: boolean) => {
    if (pressed()) return
    setPressed({ setting, on })
    await run(setting, () => changeSetting(setting, on, one(setting)?.reply ?? ""))
    setPressed(null)
  }
  /** The user has looked at the setting whose change is not clear. */
  const checked = (setting: Setting, sinceMs: number) => run(setting, () => clearChange(sinceMs))

  return { one, change: () => state()?.change ?? null, pressed, problem, done, press, checked }
}
