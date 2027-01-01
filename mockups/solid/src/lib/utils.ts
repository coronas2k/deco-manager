import { clsx, type ClassValue } from "clsx"
import { extendTailwindMerge } from "tailwind-merge"

// Without this, `text-body` counts as a colour and removes `text-foreground`.
const twMerge = extendTailwindMerge({ extend: { theme: { text: ["body", "caption"] } } })

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
