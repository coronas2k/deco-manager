import type { ReactNode } from "react"
import { Box, Flex, IconButton, Text, type BoxProps } from "@chakra-ui/react"
import { LuRefreshCw } from "react-icons/lu"
import { formatClockTime } from "@/lib/format"

export function Page({
  title,
  trailing,
  children,
}: {
  title: string
  trailing?: ReactNode
  children: ReactNode
}) {
  return (
    <Flex direction="column" h="100%" minH="0">
      <Flex
        as="header"
        align="center"
        justify="space-between"
        gap="3"
        flexShrink={0}
        px="5"
        pt="4"
        pb="3"
      >
        <Text fontSize="xl" fontWeight="semibold" letterSpacing="-0.02em" truncate>
          {title}
        </Text>
        {trailing ? (
          <Flex align="center" flexShrink={0}>
            {trailing}
          </Flex>
        ) : null}
      </Flex>
      <Box flex="1" minH="0" overflowY="auto" px="5" pb="5">
        {children}
      </Box>
    </Flex>
  )
}

export function SyncStatus({
  pulledAtUnix,
  connected,
  refreshing,
  onRefresh,
}: {
  pulledAtUnix: number | null
  connected: boolean
  refreshing: boolean
  onRefresh: () => void
}) {
  const clockTime = formatClockTime(pulledAtUnix)
  if (!clockTime && !connected) return null

  return (
    <Flex align="center" gap="1.5">
      {clockTime ? (
        <Text
          fontSize="xs"
          color="fg.muted"
          fontVariantNumeric="tabular-nums"
          whiteSpace="nowrap"
        >
          Updated {clockTime}
        </Text>
      ) : null}
      {connected ? (
        <IconButton
          aria-label="Refresh data now"
          title="Refresh data now"
          variant="ghost"
          size="xs"
          h="24px"
          w="24px"
          minW="24px"
          onClick={onRefresh}
          loading={refreshing}
          disabled={refreshing}
        >
          <LuRefreshCw />
        </IconButton>
      ) : null}
    </Flex>
  )
}

export function Group({ children, ...rest }: BoxProps) {
  return (
    <Box
      borderWidth="1px"
      borderColor="border"
      borderRadius="10px"
      overflow="hidden"
      bg="bg.panel"
      {...rest}
    >
      {children}
    </Box>
  )
}

export function GroupRow({
  label,
  value,
  trailing,
  divided = true,
}: {
  label: string
  value?: string
  trailing?: ReactNode
  divided?: boolean
}) {
  return (
    <Flex
      align="center"
      justify="space-between"
      gap="4"
      minH="36px"
      px="3"
      py="1.5"
      borderBottomWidth={divided ? "1px" : "0"}
      borderColor="border"
    >
      <Text color="fg.muted" flexShrink={0}>
        {label}
      </Text>
      {trailing ?? (
        <Text textAlign="end" truncate minW="0" title={value}>
          {value}
        </Text>
      )}
    </Flex>
  )
}
