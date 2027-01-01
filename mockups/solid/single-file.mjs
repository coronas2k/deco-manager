// Puts the built app into one file, the mockup.html of the specification, which opens without a server.
import { readFileSync, writeFileSync } from "node:fs"
import { join } from "node:path"

const dist = join(import.meta.dirname, "dist")
const read = (path) => readFileSync(join(dist, path), "utf8")
let html = read("index.html")

const style = html.match(/<link rel="stylesheet"[^>]*href="([^"]+)"[^>]*>/)
const css = read(style[1]).replace(/url\(([^)]+\.woff2)\)/g, (_, path) => {
  const font = readFileSync(join(dist, path.replace(/["']/g, "")))
  return `url(data:font/woff2;base64,${font.toString("base64")})`
})
html = html.replace(style[0], () => `<style>${css}</style>`)

const script = html.match(/<script type="module"[^>]*src="([^"]+)"[^>]*><\/script>/)
const js = read(script[1]).replaceAll("</script", "<\\/script")
html = html.replace(script[0], "").replace("</body>", () => `<script type="module">${js}</script></body>`)

const out = join(import.meta.dirname, "../../docs/specifications/ui/mockup.html")
writeFileSync(out, html)
console.log(`${out}: ${Math.round(html.length / 1024)} kB`)
