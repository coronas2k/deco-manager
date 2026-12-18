import type { ReactNode } from "react"
import { Box, Flex, Text } from "@chakra-ui/react"

export function Page({
  title,
  children,
}: {
  title: string
  children: ReactNode
}) {
  return (
    <Flex direction="column" h="100%" minH="0">
      <Box as="header" flexShrink={0} px="5" pt="4" pb="3">
        <Text fontSize="xl" fontWeight="semibold" letterSpacing="-0.02em">
          {title}
        </Text>
      </Box>
      <Box flex="1" minH="0" overflowY="auto" px="5" pb="5">
        {children}
      </Box>
    </Flex>
  )
}

export function Group({ children }: { children: ReactNode }) {
  return (
    <Box
      borderWidth="1px"
      borderColor="border"
      borderRadius="10px"
      overflow="hidden"
      bg="bg.panel"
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
        <Text textAlign="end" truncate minW="0">
          {value}
        </Text>
      )}
    </Flex>
  )
}
