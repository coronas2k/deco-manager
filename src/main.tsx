import { render } from "@solidjs/web"
import { App } from "~/components/shell"
import "./index.css"

const root = document.getElementById("root")!

// The oldest engines that can show the layout: docs/platforms.md, "Minimum versions".
if ("registerProperty" in CSS && CSS.supports("color", "color-mix(in lab, red, red)")) {
  render(() => <App />, root)
} else {
  root.textContent =
    "Deco needs a newer system web view. Update your system, or on Android update Android System WebView, then open Deco again."
}
