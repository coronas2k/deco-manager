import { createSystem, defaultConfig, defineConfig } from "@chakra-ui/react"

const fontStack =
  '-apple-system, BlinkMacSystemFont, "SF Pro Text", system-ui, "Segoe UI", sans-serif'

const config = defineConfig({
  globalCss: {
    html: {
      fontFamily: fontStack,
      fontSize: "13px",
    },
    body: {
      fontFamily: fontStack,
      fontSize: "13px",
      lineHeight: "1.35",
      bg: "bg",
      overflow: "hidden",
    },
    "::selection": {
      background: "#1BCFEB",
      color: "#041318",
    },
    "button:focus-visible, a:focus-visible, input:focus-visible": {
      outline: "2px solid #1BCFEB",
      outlineOffset: "2px",
    },
    "#root": {
      height: "100%",
    },
  },
  theme: {
    tokens: {
      fonts: {
        body: { value: fontStack },
        heading: { value: fontStack },
      },
      colors: {
        accent: { value: "#1BCFEB" },
      },
    },
  },
})

export const system = createSystem(defaultConfig, config)