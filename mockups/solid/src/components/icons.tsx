import type { JSX } from "@solidjs/web"
import {
  ArrowDown, ArrowLeft, ArrowUp, ArrowUpDown, Bell, Bot, Check, ChevronDown, ChevronRight, Copy, Eye, EyeOff, Gamepad2, Globe, Info, Lamp, Laptop, Lock,
  type LucideIcon, Monitor, MonitorSmartphone, Network, Pause, Plug, Printer, RefreshCw, Refrigerator, Router, Search, Server,
  Settings, Smartphone, Speaker, Tablet, Thermometer, TriangleExclamationPoint, Tv, Video, X,
} from "@lucide/solid"
import { createRoot, Show } from "solid-js"
import { cn } from "~/lib/utils"

export type Icon = (props: { size?: number; class?: string }) => JSX.Element

/** As in the app: each shape is built once and then copied, because a list shows hundreds of them. */
function icon(Shape: LucideIcon): Icon {
  let shape: SVGElement | undefined
  return (props) => {
    shape ??= createRoot(() => (<Shape />) as SVGElement)
    const parts = [...shape.children].map((part) => part.cloneNode())
    return (
      <svg
        viewBox="0 0 24 24"
        width={props.size ?? 17}
        height={props.size ?? 17}
        fill="none"
        stroke="currentColor"
        stroke-width="1.75"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
        class={cn("shrink-0", props.class)}
      >
        {parts}
      </svg>
    )
  }
}

export const IconNetwork = icon(Network)
export const IconDevices = icon(MonitorSmartphone)
export const IconSettings = icon(Settings)
export const IconMessages = icon(Bell)
export const IconSearch = icon(Search)
export const IconPause = icon(Pause)
export const IconRefresh = icon(RefreshCw)
export const IconClose = icon(X)
export const IconInfo = icon(Info)
export const IconWarning = icon(TriangleExclamationPoint)
export const IconLock = icon(Lock)
export const IconGlobe = icon(Globe)
export const IconRouter = icon(Router)
export const IconOpen = icon(ChevronDown)
export const IconSort = icon(ArrowUpDown)
export const IconDown = icon(ArrowDown)
export const IconUp = icon(ArrowUp)
export const IconBack = icon(ArrowLeft)
export const IconNext = icon(ChevronRight)
export const IconCopy = icon(Copy)
export const IconCheck = icon(Check)
export const IconEye = icon(Eye)
export const IconEyeOff = icon(EyeOff)

const KINDS: Record<string, Icon> = {
  tv: icon(Tv),
  monitor: icon(Monitor),
  server: icon(Server),
  video: icon(Video),
  thermometer: icon(Thermometer),
  gamepad: icon(Gamepad2),
  tablet: icon(Tablet),
  speaker: icon(Speaker),
  plug: icon(Plug),
  refrigerator: icon(Refrigerator),
  laptop: icon(Laptop),
  smartphone: icon(Smartphone),
  printer: icon(Printer),
  lamp: icon(Lamp),
  bot: icon(Bot),
}

export function ClientIcon(props: { name: string; size?: number }) {
  return <>{(KINDS[props.name] ?? KINDS.plug)({ size: props.size })}</>
}

/** The two models as they look: BE63 is tall with a ring and a swoosh, X55 Pro is low with a black lid. Any other model gets the tall one. */
export function DecoIcon(props: { model: string; off: boolean; size: number }) {
  return (
    <svg
      viewBox="0 0 24 24"
      width={props.size}
      height={props.size}
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
      data-off={props.off ? "" : undefined}
      class="deco-icon shrink-0"
    >
      <Show
        when={props.model.startsWith("X55")}
        fallback={
          <>
            <path d="M5 5.4v13.4c0 1.6 3.1 2.9 7 2.9s7-1.3 7-2.9V5.4" />
            <ellipse cx="12" cy="5.4" rx="7" ry="3" />
            <ellipse cx="12" cy="5.5" rx="4.1" ry="1.35" stroke-width="1" />
            <path d="M19 9.6c-5.6 1.3-9.6 5.4-10.6 11.6" stroke-width="1.2" />
          </>
        }
      >
        <path d="M4 7v10.5c0 1.8 3.6 3.2 8 3.2s8-1.4 8-3.2V7" />
        <ellipse cx="12" cy="7" rx="8" ry="3.2" fill="currentColor" />
        <path d="M8.3 6.1l3.5 1.1" stroke="var(--background)" stroke-width="1.3" />
      </Show>
    </svg>
  )
}
