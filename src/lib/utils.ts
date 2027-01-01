import { clsx, type ClassValue } from "clsx"
import { extendTailwindMerge } from "tailwind-merge"

/** The text sizes of index.css. Without them `text-body` would count as a colour. */
const twMerge = extendTailwindMerge({
  extend: { theme: { text: ["caption", "body", "name", "subheading", "heading", "title", "code", "figure", "display"] } },
})

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
