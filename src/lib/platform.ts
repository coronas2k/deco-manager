/** iPadOS presents itself as a Mac, but no Mac has a touch screen. */
export function isPhoneSystem(userAgent: string, touchPoints: number): boolean {
  return /Android|iPhone|iPad|iPod/.test(userAgent) || (/Macintosh/.test(userAgent) && touchPoints > 1)
}

/** In a browser, served by our own server. The apps have Tauri around the page. */
export const onWeb = !("__TAURI_INTERNALS__" in globalThis)
