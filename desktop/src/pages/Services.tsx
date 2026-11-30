import { useState } from "react"
import {
  Box,
  Button,
  Field,
  Flex,
  IconButton,
  Input,
  SimpleGrid,
  Text,
  Wrap,
} from "@chakra-ui/react"
import { Page } from "@/components/chrome"
import { LuEye, LuEyeOff } from "react-icons/lu"
import { connect, disconnect, discover, pull } from "@/lib/mesh"
import type { FoundUnit, UiSnapshot } from "@/lib/types"

type ServicesProps = {
  snapshot: UiSnapshot
}

export function Services({ snapshot }: ServicesProps) {
  const [host, setHost] = useState("")
  const [email, setEmail] = useState("")
  const [password, setPassword] = useState("")
  const [showPassword, setShowPassword] = useState(false)
  const [found, setFound] = useState<FoundUnit[]>([])
  const [actionError, setActionError] = useState("")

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

  async function handleDiscover() {
    setActionError("")
    try {
      setFound(await discover())
    } catch (err) {
      setActionError(err instanceof Error ? err.message : String(err))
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

  const statusLine =
    snapshot.status === "connecting"
      ? "Signing in…"
      : snapshot.status === "connected"
        ? `Signed in to ${snapshot.host || host}`
        : ""

  return (
    <Page title="Services">
      {statusLine ? (
        <Text color="fg.muted" mb="3">
          {statusLine}
        </Text>
      ) : null}

      <Box
        borderWidth="1px"
        borderColor="border"
        borderRadius="10px"
        bg="bg.panel"
        p="4"
      >
      <SimpleGrid columns={{ base: 1, md: 2 }} gap="4" alignItems="end">
        <Field.Root gridColumn={{ md: "1 / -1" }}>
          <Field.Label>Deco address</Field.Label>
          <Input
            value={host}
            onChange={(e) => setHost(e.target.value)}
            autoComplete="off"
          />
        </Field.Root>

        <Field.Root w="full">
          <Field.Label>Account email</Field.Label>
          <Input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            autoComplete="username"
          />
        </Field.Root>

        <Field.Root w="full">
          <Field.Label>Account password</Field.Label>
          <Flex gap="2" w="full">
            <Input
              flex="1"
              minW="0"
              type={showPassword ? "text" : "password"}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete="current-password"
            />
            <IconButton
              aria-label={showPassword ? "Hide password" : "Show password"}
              variant="outline"
              onClick={() => setShowPassword((v) => !v)}
            >
              {showPassword ? <LuEyeOff /> : <LuEye />}
            </IconButton>
          </Flex>
        </Field.Root>

        <Flex gridColumn={{ md: "1 / -1" }} justify="flex-end" gap="2" wrap="wrap">
          {connected ? (
            <Button variant="outline" onClick={() => void handlePull()}>
              Refresh data now
            </Button>
          ) : null}
          {connected ? (
            <Button variant="outline" onClick={() => void handleDisconnect()}>
              Disconnect
            </Button>
          ) : null}
          <Button variant="outline" onClick={() => void handleDiscover()}>
            Find my Deco
          </Button>
          <Button
            onClick={() => void handleConnect()}
            loading={snapshot.status === "connecting"}
          >
            Connect
          </Button>
        </Flex>
      </SimpleGrid>
      </Box>

      {found.length > 0 ? (
        <Wrap gap="2">
          {found.map((unit) => (
            <Button
              key={unit.ip}
              variant="outline"
              size="sm"
              onClick={() => setHost(unit.ip)}
            >
              {unit.ssid ? `${unit.ip} (${unit.ssid})` : unit.ip}
            </Button>
          ))}
        </Wrap>
      ) : null}

      {errorText ? (
        <Text color="fg.error" mt="3">
          {errorText}
        </Text>
      ) : null}
    </Page>
  )
}
