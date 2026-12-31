/** iPadOS presents itself as a Mac, but no Mac has a touch screen. */
export function isPhoneSystem(userAgent: string, touchPoints: number): boolean {
  return /Android|iPhone|iPad|iPod/.test(userAgent) || (/Macintosh/.test(userAgent) && touchPoints > 1)
}

/** The desktop build for the safe changes of rule 1 in CLAUDE.md. Its parts are not even in the files of other builds. */
export const trialBuild = import.meta.env.MODE === "trial"

/** In a browser, served by our own server. The apps have Tauri around the page. */
export const onWeb = !("__TAURI_INTERNALS__" in globalThis)
