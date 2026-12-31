import type { JSX } from "@solidjs/web"
import {
  ArrowDown,
  ArrowUp,
  Bell,
  Check,
  ChevronLeft,
  ChevronRight,
  CircleQuestionMark,
  Copy,
  Cpu,
  Cylinder,
  Ellipsis,
  Gamepad2,
  Globe,
  House,
  Info,
  Laptop,
  type LucideIcon,
  Monitor,
  MonitorSmartphone,
  Moon,
  Network,
  OctagonExclamationPoint,
  PcCase,
  Plug,
  Printer,
  RefreshCw,
  Shield,
  Smartphone,
  Sun,
  Tablet,
  TriangleExclamationPoint,
  Tv,
  Watch,
  Wifi,
} from "@lucide/solid"
import { cn } from "~/lib/utils"

export type Icon = (props: { size?: number; class?: string }) => JSX.Element

function icon(Shape: LucideIcon): Icon {
  return (props) => (
    <Shape
      size={props.size ?? 18}
      strokeWidth={1.75}
      aria-hidden="true"
      class={cn("shrink-0", props.class)}
    />
  )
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
