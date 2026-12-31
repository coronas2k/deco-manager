// Serves dist/, or the folder in DECO_DIST, with the content security policy of the real app.
import { readFile } from "node:fs/promises"
import { createServer } from "node:http"
import { extname, join, normalize } from "node:path"
import { fileURLToPath } from "node:url"

const root = fileURLToPath(new URL("..", import.meta.url))
const config = JSON.parse(await readFile(join(root, "src-tauri/tauri.conf.json"), "utf8"))
const policy = Object.entries(config.app.security.csp)
  .map(([name, value]) => `${name} ${value}`)
  .join("; ")

const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".css": "text/css",
  ".woff2": "font/woff2",
}

createServer(async (request, response) => {
  const path = normalize(new URL(request.url ?? "/", "http://localhost").pathname)
  const file = path === normalize("/") ? "index.html" : path
  try {
    const body = await readFile(join(root, process.env.DECO_DIST ?? "dist", file))
    response.writeHead(200, {
      "Content-Type": TYPES[extname(file)] ?? "application/octet-stream",
      "Content-Security-Policy": policy,
    })
    response.end(body)
  } catch {
    response.writeHead(404).end()
  }
}).listen(4173, "localhost")
