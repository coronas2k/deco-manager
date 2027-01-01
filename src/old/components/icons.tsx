import type { JSX } from "@solidjs/web"
import {
  ArrowDown,
  ArrowUp,
  ArrowDownNarrowWide,
  ArrowUpNarrowWide,
  Bell,
  ChevronDown,
  Check,
  ChevronLeft,
  ChevronRight,
  CircleQuestionMark,
  Copy,
  Cpu,
  Cylinder,
  Ellipsis,
  Eye,
  EyeOff,
  Gamepad2,
  Globe,
  House,
  Info,
  Laptop,
  Lock,
  type LucideIcon,
  Monitor,
  MonitorSmartphone,
  Moon,
  Network,
  OctagonExclamationPoint,
  Pause,
  PcCase,
  Plug,
  Printer,
  RefreshCw,
  Search,
  Shield,
  Smartphone,
  Sun,
  Tablet,
  TriangleExclamationPoint,
  Tv,
  Watch,
  Wifi,
  X,
} from "@lucide/solid"
import { createRoot } from "solid-js"
import { cn } from "~/lib/utils"

export type Icon = (props: { size?: number; class?: string }) => JSX.Element

function icon(Shape: LucideIcon): Icon {
  // The library takes long to build a shape, and a list shows hundreds of them:
  // each one is built once and then copied.
  let shape: SVGElement | undefined
  return (props) => {
    shape ??= createRoot(() => (<Shape />) as SVGElement)
    const parts = [...shape.children].map((part) => part.cloneNode())
    return (
      <svg
        viewBox="0 0 24 24"
        width={props.size ?? 18}
        height={props.size ?? 18}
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

export const IconOverview = icon(House)
export const IconClients = icon(MonitorSmartphone)
export const IconDeco = icon(Cylinder)
export const IconWifi = icon(Wifi)
export const IconInternet = icon(Globe)
export const IconLocalNetwork = icon(Network)
export const IconSecurity = icon(Shield)
export const IconMessages = icon(Bell)
export const IconConnection = icon(Plug)
export const IconAbout = icon(Info)
export const IconThemeSystem = icon(Monitor)
export const IconThemeLight = icon(Sun)
export const IconThemeDark = icon(Moon)
export const IconRefresh = icon(RefreshCw)
export const IconChevronRight = icon(ChevronRight)
export const IconChevronLeft = icon(ChevronLeft)
export const IconChevronDown = icon(ChevronDown)
export const IconPause = icon(Pause)
export const IconSearch = icon(Search)
export const IconClear = icon(X)
export const IconSortAscending = icon(ArrowUpNarrowWide)
export const IconSortDescending = icon(ArrowDownNarrowWide)
export const IconEye = icon(Eye)
export const IconEyeOff = icon(EyeOff)
export const IconInfo = icon(Info)
export const IconLock = icon(Lock)
export const IconMore = icon(Ellipsis)
export const IconDown = icon(ArrowDown)
export const IconUp = icon(ArrowUp)
export const IconWarning = icon(TriangleExclamationPoint)
export const IconError = icon(OctagonExclamationPoint)
export const IconCopy = icon(Copy)
export const IconCheck = icon(Check)
export const IconPhone = icon(Smartphone)
export const IconTablet = icon(Tablet)
export const IconLaptop = icon(Laptop)
export const IconComputer = icon(PcCase)
export const IconPrinter = icon(Printer)
export const IconTv = icon(Tv)
export const IconGame = icon(Gamepad2)
export const IconWatch = icon(Watch)
export const IconIot = icon(Cpu)
export const IconDevice = icon(CircleQuestionMark)

/** The icon for the client type that the router reports. */
export function clientIcon(kind: string): Icon {
  switch (kind.toLowerCase().replace(/[\s_-]/g, "")) {
    case "phone":
      return IconPhone
    case "tablet":
      return IconTablet
    case "laptop":
      return IconLaptop
    case "pc":
    case "desktop":
    case "computer":
      return IconComputer
    case "printer":
      return IconPrinter
    case "tv":
    case "smarttv":
    case "entertainment":
      return IconTv
    case "game":
    case "gameconsole":
    case "console":
      return IconGame
    case "watch":
    case "wearable":
      return IconWatch
    case "iot":
    case "iotdevice":
      return IconIot
    default:
      return IconDevice
  }
}
