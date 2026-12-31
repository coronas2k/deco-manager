/** iPadOS presents itself as a Mac, but no Mac has a touch screen. */
export function isPhoneSystem(userAgent: string, touchPoints: number): boolean {
  return /Android|iPhone|iPad|iPod/.test(userAgent) || (/Macintosh/.test(userAgent) && touchPoints > 1)
}
