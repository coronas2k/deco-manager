import { createSignal, For, onSettled, Show } from "solid-js"
import { Skeleton } from "~/components/ui/skeleton"
import type { PageId } from "~/lib/pages"

/** Only while the first reading is on its way. C-15. */
export function Placeholders(props: { page: PageId }) {
  // A fast answer needs no placeholders.
  const [late, setLate] = createSignal(false)
  onSettled(() => {
    const timer = setTimeout(() => setLate(true), 200)
    return () => clearTimeout(timer)
  })
  return (
    <div aria-busy="true">
      <h1 tabindex="-1" class="sr-only">
        Loading
      </h1>
      <Show when={late()}>
        <Show when={props.page === "network"} fallback={<Rows />}>
          <Skeleton class="mb-2 h-6 w-52" />
          <Skeleton class="mb-9 h-4 w-40" />
          <div class="grid grid-cols-3 gap-9 phone:grid-cols-1">
            <For each={[0, 1, 2]}>
              {() => (
                <div>
                  <div class="flex items-center">
                    <Skeleton class="size-10 rounded-lg" />
                    <Skeleton class="h-0.5 flex-1 rounded-none phone:hidden" />
                  </div>
                  <div class="mt-5 grid gap-5 pl-10">
                    <For each={[0, 1, 2]}>{() => <Skeleton class="h-4" />}</For>
                  </div>
                </div>
              )}
            </For>
          </div>
        </Show>
      </Show>
    </div>
  )
}

const Rows = () => (
  <div class="grid max-w-160 gap-6">
    <For each={[0, 1, 2, 3, 4]}>
      {() => (
        <div class="flex justify-between">
          <Skeleton class="h-4 w-24" />
          <Skeleton class="h-4 w-36" />
        </div>
      )}
    </For>
  </div>
)
