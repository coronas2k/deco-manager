import type { JSX } from "@solidjs/web"
import { createSignal, onSettled, Show } from "solid-js"
import { CopyButton } from "~/components/copy-button"
import { IconDown, IconUp } from "~/components/icons"
import { Button } from "~/components/ui/button"
import { Skeleton } from "~/components/ui/skeleton"
import type { Tone } from "~/lib/connection"
import { rateLabel } from "~/lib/format"
import { placeLabel } from "~/lib/nav"
import { cn } from "~/lib/utils"
import { useDeco } from "~/state"

const TONES: Record<Tone, string> = {
  ok: "bg-ok",
  warn: "bg-warn",
  destructive: "bg-destructive",
  idle: "bg-idle",
}

/** Always stands next to a word that says the same. */
export function StatusDot(props: { tone: Tone; class?: string }) {
  return <span aria-hidden="true" class={cn("status-dot block size-2", TONES[props.tone], props.class)} />
}

/** Text that came from the router. Its own direction decides how it reads, not where it stands. */
export function RouterText(props: { text: string; class?: string }) {
  return (
    <bdi dir="auto" title={props.text} class={cn("block truncate text-left", props.class)}>
      {props.text}
    </bdi>
  )
}

export function SectionHeading(props: { title: string; count?: number; action?: JSX.Element }) {
  return (
    <div class="mb-1 flex items-center justify-between gap-6">
      <h2 class="text-[0.8125rem]/5 font-semibold">
        {props.title}
        <Show when={props.count !== undefined}>
          <span class="ml-2 font-normal text-muted-foreground">{props.count}</span>
        </Show>
      </h2>
      {props.action}
    </div>
  )
}

/** The sections of a screen, below each other. */
export function Sections(props: { children: JSX.Element }) {
  return <div class="grid max-w-[44rem] gap-6 wide:gap-8">{props.children}</div>
}

/** A titled group of `Row` and `ValueRow`. */
export function Values(props: { title: string; children: JSX.Element }) {
  return (
    <section class="min-w-0">
      <SectionHeading title={props.title} />
      <dl class="@container">{props.children}</dl>
    </section>
  )
}

type RowProps = {
  label: string
  caption?: string
  /** The label is the name of a thing and may take the room that the value leaves. */
  named?: boolean
}

/** A read-only line. Goes inside a `<dl>`. */
export function Row(props: RowProps & { children: JSX.Element }) {
  return (
    <div class="flex min-h-11 justify-between gap-6 @max-[14rem]:flex-wrap @max-[14rem]:gap-y-0 border-b border-border py-3 last:border-b-0 pointer-coarse:min-h-13">
      <dt class={["font-medium", props.named ? "min-w-0" : "max-w-[45%] shrink-0"]}>
        <bdi class="block text-left wrap-anywhere">{props.label}</bdi>
        <Show when={props.caption}>
          <bdi class="block text-left text-xs font-normal wrap-anywhere text-muted-foreground">{props.caption}</bdi>
        </Show>
      </dt>
      <dd class={["flex items-start justify-end gap-2 text-right text-muted-foreground", props.named ? "shrink-0" : "min-w-0"]}>
        {props.children}
      </dd>
    </div>
  )
}

/** A `Row` with text. `copy` is what its button copies; without it there is no button. */
export function ValueRow(props: RowProps & { value: string; copy?: string }) {
  let value!: HTMLElement
  return (
    <Row label={props.label} caption={props.caption}>
      <bdi ref={value} class="min-w-0 wrap-anywhere">
        {props.value || "Not reported"}
      </bdi>
      <Show when={props.copy}>
        {(text) => <CopyButton text={text()} label={props.label} source={() => value} />}
      </Show>
    </Row>
  )
}

/** Stands where a list or a table would be. */
export function EmptyLine(props: { text: string }) {
  return <p class="py-3 text-muted-foreground">{props.text}</p>
}

/** The Deco did not answer the request behind a whole screen. */
export function NotReported() {
  return <EmptyState title="Not reported" text="This Deco did not answer the request for this information." />
}

/** A rate that nobody reported. A screen reader would spell out the dashes. */
export function NoRate() {
  return (
    <>
      <span aria-hidden="true">- -</span>
      <span class="sr-only">No rate</span>
    </>
  )
}

/** One large rate. Goes inside a `<dl>`. */
export function Metric(props: { label: string; kbps: number }) {
  const parts = () => rateLabel(props.kbps).split(" ")
  return (
    <div class="min-w-36">
      <dt class="text-[0.8125rem]/[1.125rem] text-muted-foreground">{props.label}</dt>
      <dd class="text-[2.25rem]/10 wide:text-[2.75rem]/12">
        <Show when={props.kbps >= 0} fallback={<NoRate />}>
          {parts()[0]} <span class="text-base">{parts()[1]}</span>
        </Show>
      </dd>
    </div>
  )
}

/** Up to four of `Figure`: in one row, or in two columns where that is too wide. */
export function Figures(props: { children: JSX.Element }) {
  return (
    <div class="@container">
      <dl class="grid grid-cols-2 gap-x-6 gap-y-3 @md:flex">{props.children}</dl>
    </div>
  )
}

/** One value of a detail, such as "12 Mbps". Null when it was not reported. */
export function Figure(props: { label: string; value: string | null }) {
  const parts = () => /^(\d\S*) (.+)$/.exec(props.value ?? "")
  return (
    <div class="min-w-18">
      <dt class="text-xs text-muted-foreground">{props.label}</dt>
      <dd class="text-2xl/8">
        <Show when={props.value !== null} fallback={<NoValue />}>
          <Show when={props.value !== "- -"} fallback={<NoRate />}>
            <Show when={parts()} fallback={props.value}>
              {(it) => (
                <>
                  {it()[1]} <span class="text-sm">{it()[2]}</span>
                </>
              )}
            </Show>
          </Show>
        </Show>
      </dd>
    </div>
  )
}

/** A missing part next to parts that are known. */
export function NoValue() {
  return (
    <>
      <span aria-hidden="true">—</span>
      <span class="sr-only">Not reported</span>
    </>
  )
}

/** Both rates of a list row: down above up. */
export function Rates(props: { down: number | null; up: number | null }) {
  return (
    <span class="shrink-0 text-right text-xs tabular-nums">
      <Show when={props.down !== 0 || props.up !== 0} fallback={<span class="text-muted-foreground">Idle</span>}>
        <span class="flex items-center justify-end gap-1">
          <IconDown size={12} class="text-muted-foreground" />
          <span class="sr-only">Down</span>
          <Rate kbps={props.down} />
        </span>
        <span class="flex items-center justify-end gap-1">
          <IconUp size={12} class="text-muted-foreground" />
          <span class="sr-only">Up</span>
          <Rate kbps={props.up} />
        </span>
      </Show>
    </span>
  )
}

function Rate(props: { kbps: number | null }) {
  return <>{props.kbps === null ? <NoValue /> : props.kbps < 0 ? <NoRate /> : rateLabel(props.kbps)}</>
}

export function EmptyState(props: { title: string; text: string; action?: string; onAction?: () => void }) {
  return (
    <div class="pt-6">
      <p class="font-medium">{props.title}</p>
      <p class="mt-1 text-[0.8125rem]/[1.125rem] text-muted-foreground">{props.text}</p>
      <Show when={props.action}>
        <Button variant="outline" class="mt-4" onClick={() => props.onAction?.()}>
          {props.action}
        </Button>
      </Show>
    </div>
  )
}

export function NotBuiltYet() {
  const deco = useDeco()
  return <EmptyState title={placeLabel(deco.place())} text="This screen is not built yet." />
}

/** Stands in for a screen without data. A short wait shows nothing at all. */
export function LoadingRows() {
  const [late, setLate] = createSignal(false)
  onSettled(() => {
    const timer = setTimeout(() => setLate(true), 200)
    return () => clearTimeout(timer)
  })
  return (
    <div aria-busy="true">
      <span class="sr-only">Loading</span>
      <Show when={late()}>
        <LoadingRow />
        <LoadingRow />
        <LoadingRow />
        <LoadingRow />
        <LoadingRow />
      </Show>
    </div>
  )
}

function LoadingRow() {
  return (
    <div class="flex min-h-11 items-center justify-between border-b border-border last:border-b-0">
      <Skeleton class="h-4 w-24" />
      <Skeleton class="h-4 w-36" />
    </div>
  )
}
