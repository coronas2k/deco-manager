import { useEffect, useRef, useState } from "react"
import {
  Box,
  Button,
  Flex,
  IconButton,
  Menu,
  Portal,
  Stack,
  Text,
} from "@chakra-ui/react"
import { useTheme } from "next-themes"
import {
  LuCable,
  LuInfo,
  LuLayoutDashboard,
  LuMessageSquare,
  LuRouter,
  LuSettings,
  LuUsers,
  LuWifi,
} from "react-icons/lu"
import type { IconType } from "react-icons"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { emptySnapshot } from "@/lib/empty-snapshot"
import { currentSnapshot, listenSnapshot, savedLogin } from "@/lib/mesh"
import type { UiSnapshot } from "@/lib/types"
import { About } from "@/pages/About"
import { Clients } from "@/pages/Clients"
import { Dashboard } from "@/pages/Dashboard"
import { Messages } from "@/pages/Messages"
import { Services } from "@/pages/Services"
import { Units } from "@/pages/Units"
import { Wifi } from "@/pages/Wifi"

const NAV: { id: PageId; label: string; icon: IconType }[] = [
  { id: "dashboard", label: "Dashboard", icon: LuLayoutDashboard },
  { id: "units", label: "Deco Units", icon: LuRouter },
  { id: "clients", label: "Clients", icon: LuUsers },
  { id: "wifi", label: "Wi-Fi", icon: LuWifi },
  { id: "messages", label: "Messages", icon: LuMessageSquare },
  { id: "services", label: "Services", icon: LuCable },
  { id: "about", label: "About", icon: LuInfo },
]

let latestSnapshot: UiSnapshot = emptySnapshot()

type PageId =
  | "dashboard"
  | "units"
  | "clients"
  | "wifi"
  | "messages"
  | "services"
  | "about"

const APPEARANCE = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
] as const

function AppearanceMenu() {
  const { theme, setTheme } = useTheme()
  const current =
    theme === "light" || theme === "dark" || theme === "system"
      ? theme
      : "system"

  return (
    <Menu.Root positioning={{ placement: "top-start", gutter: 8 }}>
      <Menu.Trigger asChild>
        <IconButton
          aria-label="Settings"
          variant="ghost"
          size="sm"
          h="28px"
          w="28px"
          minW="28px"
        >
          <LuSettings />
        </IconButton>
      </Menu.Trigger>
      <Portal>
        <Menu.Positioner>
          <Menu.Content minW="10rem">
            <Menu.ItemGroup>
              <Menu.ItemGroupLabel>Appearance</Menu.ItemGroupLabel>
              <Menu.RadioItemGroup
                value={current}
                onValueChange={(details) => setTheme(details.value)}
              >
                {APPEARANCE.map((item) => (
                  <Menu.RadioItem key={item.value} value={item.value}>
                    {item.label}
                    <Menu.ItemIndicator />
                  </Menu.RadioItem>
                ))}
              </Menu.RadioItemGroup>
            </Menu.ItemGroup>
          </Menu.Content>
        </Menu.Positioner>
      </Portal>
    </Menu.Root>
  )
}

function ConnectionStatus({ snapshot }: { snapshot: UiSnapshot }) {
  const connected = snapshot.status === "connected"
  const label = connected
    ? snapshot.host || "Connected"
    : snapshot.status === "connecting"
      ? "Signing in"
      : "Disconnected"

  return (
    <Flex align="center" gap="2" h="28px" px="2" mb="2" flexShrink={0}>
      <Box
        boxSize="8px"
        borderRadius="full"
        flexShrink={0}
        bg={connected ? "green.400" : "yellow.400"}
        aria-hidden
      />
      <Text fontSize="xs" color="fg.muted" truncate flex="1" title={label}>
        {label}
      </Text>
      <AppearanceMenu />
    </Flex>
  )
}

export default function App() {
  const [page, setPage] = useState<PageId>("services")
  const [snapshot, setSnapshot] = useState<UiSnapshot>(latestSnapshot)
  const [hasSavedLogin, setHasSavedLogin] = useState(false)
  const autoNavDoneRef = useRef(false)

  useEffect(() => {
    void getCurrentWindow()
      .setTitle("Deco")
      .catch(() => {
        // The browser preview has no window title permission.
      })
  }, [])

  useEffect(() => {
    let cancelled = false
    let receivedEvent = false
    let unlisten: (() => void) | undefined

    void listenSnapshot((snap) => {
      if (cancelled) return
      receivedEvent = true
      latestSnapshot = snap
      setSnapshot(snap)
    })
      .then((fn) => {
        if (cancelled) {
          fn()
          return
        }
        unlisten = fn
        return currentSnapshot().then((snap) => {
          if (cancelled || receivedEvent) return
          latestSnapshot = snap
          setSnapshot(snap)
        })
      })
      .catch(() => {
        // The browser preview has no Tauri runtime.
      })

    return () => {
      cancelled = true
      unlisten?.()
    }
  }, [])

  useEffect(() => {
    let cancelled = false
    void savedLogin()
      .then((login) => {
        if (!cancelled && login) {
          setHasSavedLogin(true)
        }
      })
      .catch(() => {
        // The browser preview has no Tauri runtime.
      })
    return () => {
      cancelled = true
    }
  }, [])

  useEffect(() => {
    if (autoNavDoneRef.current) return
    if (snapshot.status === "failed") {
      autoNavDoneRef.current = true
      return
    }
    if (
      hasSavedLogin &&
      snapshot.status === "connected" &&
      snapshot.log.length > 0
    ) {
      autoNavDoneRef.current = true
      setPage("dashboard")
    }
  }, [hasSavedLogin, snapshot.status, snapshot.log.length])

  function handleSelectPage(nextPage: PageId) {
    autoNavDoneRef.current = true
    setPage(nextPage)
  }

  function renderContent() {
    switch (page) {
      case "dashboard":
        return <Dashboard snapshot={snapshot} />
      case "units":
        return <Units snapshot={snapshot} />
      case "clients":
        return <Clients snapshot={snapshot} />
      case "wifi":
        return <Wifi snapshot={snapshot} />
      case "messages":
        return <Messages snapshot={snapshot} />
      case "services":
        return <Services snapshot={snapshot} />
      case "about":
        return <About snapshot={snapshot} />
    }
  }

  return (
    <Flex h="100vh" overflow="hidden">
      <Flex
        direction="column"
        w="220px"
        h="100vh"
        flexShrink={0}
        borderEndWidth="1px"
        borderColor="border"
        bg="bg.subtle"
      >
        <Stack gap="1px" px="2" pt="3" pb="2" flex="1" minH={0} overflowY="auto">
          {NAV.map((item) => {
            const Icon = item.icon
            const selected = page === item.id
            return (
              <Button
                key={item.id}
                size="sm"
                variant="ghost"
                justifyContent="flex-start"
                gap="2"
                h="28px"
                px="2"
                borderRadius="6px"
                fontWeight="normal"
                bg={selected ? "#1BCFEB" : "transparent"}
                color={selected ? "#041318" : "fg"}
                _hover={{ bg: selected ? "#1BCFEB" : "bg.muted" }}
                onClick={() => handleSelectPage(item.id)}
              >
                <Box
                  as="span"
                  display="inline-flex"
                  alignItems="center"
                  justifyContent="center"
                  boxSize="16px"
                  flexShrink={0}
                >
                  <Icon size={16} />
                </Box>
                {item.label}
              </Button>
            )
          })}
        </Stack>
        <ConnectionStatus snapshot={snapshot} />
      </Flex>
      <Box flex="1" minW={0} h="100vh" overflow="hidden" bg="bg">
        {renderContent()}
      </Box>
    </Flex>
  )
}
