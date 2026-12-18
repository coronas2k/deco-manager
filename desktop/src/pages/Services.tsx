import { useEffect, useState } from "react"
import {
  Box,
  Button,
  Combobox,
  Field,
  Flex,
  IconButton,
  Input,
  Portal,
  Stack,
  Text,
  useListCollection,
} from "@chakra-ui/react"
import { Page } from "@/components/chrome"
import { LuEye, LuEyeOff } from "react-icons/lu"
import { connect, disconnect, discover, pull, savedLogin } from "@/lib/mesh"
import type { FoundUnit, UiSnapshot } from "@/lib/types"

type ServicesProps = {
  snapshot: UiSnapshot
}

const controlH = "36px"

export function Services({ snapshot }: ServicesProps) {
  const [host, setHost] = useState("")
  const [email, setEmail] = useState("")
  const [password, setPassword] = useState("")
  const [showPassword, setShowPassword] = useState(false)
  const [actionError, setActionError] = useState("")
  const [saved, setSaved] = useState(false)
  const [scanning, setScanning] = useState(false)

  const { collection, set, filter } = useListCollection<FoundUnit>({
    initialItems: [],
    itemToString: (unit) => unit.ip,
    itemToValue: (unit) => unit.ip,
    filter: (itemText, filterText) =>
      itemText.toLowerCase().includes(filterText.trim().toLowerCase()),
  })

  useEffect(() => {
    let cancelled = false
    void savedLogin()
      .then((login) => {
        if (cancelled || !login) return
        setSaved(true)
        setHost((current) => current || login.host)
        setEmail((current) => current || login.email)
      })
      .catch(() => {})
    return () => {
      cancelled = true
    }
  }, [])

  const connected = snapshot.status === "connected"
  const errorText =
    actionError ||
    (snapshot.status === "failed" &&
    snapshot.error &&
    snapshot.error !== "not signed in"
      ? snapshot.error
      : "")

  async function handleConnect() {
    setActionError("")
    try {
      await connect(host, email, password)
    } catch (err) {
      setActionError(err instanceof Error ? err.message : String(err))
    }
  }

  async function refreshFound() {
    setScanning(true)
    setActionError("")
    try {
      const units = await discover()
      set(units)
      filter("")
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err)
      if (message !== "discover already in progress") setActionError(message)
    } finally {
      setScanning(false)
    }
  }

  async function handlePull() {
    setActionError("")
    try {
      await pull()
    } catch (err) {
      setActionError(err instanceof Error ? err.message : String(err))
    }
  }

  async function handleDisconnect() {
    setActionError("")
    try {
      await disconnect()
    } catch (err) {
      setActionError(err instanceof Error ? err.message : String(err))
    }
  }

  return (
    <Page title="Services">
      <Box
        borderWidth="1px"
        borderColor="border"
        borderRadius="10px"
        bg="bg.panel"
        p="4"
      >
        <Stack gap="3">
          <Field.Root>
            <Field.Label>Deco address</Field.Label>
            <Combobox.Root
              collection={collection}
              inputValue={host}
              allowCustomValue
              openOnClick
              size="sm"
              w="full"
              onInputValueChange={(details) => {
                setHost(details.inputValue)
                filter(details.inputValue)
              }}
              onValueChange={(details) => {
                const next = details.value[0]
                if (next) setHost(next)
              }}
              onOpenChange={(details) => {
                if (details.open) void refreshFound()
              }}
            >
              <Combobox.Control h={controlH}>
                <Combobox.Input placeholder="Select or type an address" h={controlH} />
                <Combobox.IndicatorGroup>
                  <Combobox.Trigger />
                </Combobox.IndicatorGroup>
              </Combobox.Control>
              <Portal>
                <Combobox.Positioner>
                  <Combobox.Content>
                    <Combobox.Empty>
                      {scanning ? "Looking for Decos…" : "No Decos found"}
                    </Combobox.Empty>
                    <Combobox.List>
                      {collection.items.map((unit) => (
                        <Combobox.Item key={unit.ip} item={unit}>
                          <Combobox.ItemText>
                            {unit.ssid ? `${unit.ip} · ${unit.ssid}` : unit.ip}
                          </Combobox.ItemText>
                        </Combobox.Item>
                      ))}
                    </Combobox.List>
                  </Combobox.Content>
                </Combobox.Positioner>
              </Portal>
            </Combobox.Root>
          </Field.Root>

          <Flex gap="3" align="start">
            <Field.Root flex="1" minW="0">
              <Field.Label>Account email</Field.Label>
              <Input
                h={controlH}
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                autoComplete="username"
              />
            </Field.Root>

            <Field.Root flex="1" minW="0">
              <Field.Label>Account password</Field.Label>
              <Box position="relative">
                <Input
                  h={controlH}
                  pe="10"
                  type={showPassword ? "text" : "password"}
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  autoComplete="current-password"
                />
                <IconButton
                  aria-label={showPassword ? "Hide password" : "Show password"}
                  variant="ghost"
                  position="absolute"
                  top="1px"
                  right="1px"
                  h="34px"
                  w="34px"
                  minW="34px"
                  onClick={() => setShowPassword((v) => !v)}
                >
                  {showPassword ? <LuEyeOff /> : <LuEye />}
                </IconButton>
              </Box>
            </Field.Root>
          </Flex>

          {saved && password.length === 0 ? (
            <Text color="fg.muted" fontSize="xs">
              Saved on this Mac. Leave the password blank to use it.
            </Text>
          ) : null}

          <Flex justify="flex-end" gap="2">
            {connected ? (
              <Button variant="outline" size="sm" h={controlH} onClick={() => void handlePull()}>
                Refresh data now
              </Button>
            ) : null}
            {connected ? (
              <Button
                variant="outline"
                size="sm"
                h={controlH}
                onClick={() => void handleDisconnect()}
              >
                Disconnect
              </Button>
            ) : null}
            <Button
              size="sm"
              h={controlH}
              onClick={() => void handleConnect()}
              loading={snapshot.status === "connecting"}
            >
              Connect
            </Button>
          </Flex>
        </Stack>
      </Box>

      {errorText ? (
        <Text color="fg.error" mt="3">
          {errorText}
        </Text>
      ) : null}
    </Page>
  )
}
