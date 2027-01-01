import { onWeb } from "~/lib/platform"

const onMac = typeof navigator !== "undefined" && /Mac/.test(navigator.userAgent)

/** "Ctrl F", or "⌘F" on a Mac. None in a browser, where these keys belong to the browser. */
export const shortcut = (key: string): string | undefined => (onWeb ? undefined : onMac ? `⌘${key}` : `Ctrl ${key}`)
