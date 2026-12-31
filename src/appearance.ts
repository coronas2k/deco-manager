import { createPrefersDark } from "@solid-primitives/media"
import { makePersisted } from "@solid-primitives/storage"
import { createEffect, createMemo, createSignal } from "solid-js"

const APPEARANCES = ["system", "light", "dark"] as const
export type Appearance = (typeof APPEARANCES)[number]

/** A choice that survives a restart. Anything unknown in the storage counts as `initial`. */
export function stored<T extends string>(name: string, allowed: readonly T[], initial: T) {
  const [text, setText] = makePersisted(createSignal<string>(initial), {
    name,
    storage: localStorage,
    serialize: (value) => value,
    deserialize: (value) => value,
  })
  const choice = () => allowed.find((value) => value === text()) ?? initial
  return [choice, (value: string) => void setText(value)] as const
}

/** Light or dark. Call it once, inside the root component. */
export function createAppearance() {
  const [appearance, setAppearance] = stored("deco-appearance", APPEARANCES, "system")
  const prefersDark = createPrefersDark()
  const theme = createMemo(() => (appearance() === "system" ? (prefersDark() ? "dark" : "light") : appearance()))
  createEffect(theme, (name) => {
    document.documentElement.className = name
  })
  return { appearance, setAppearance }
}
