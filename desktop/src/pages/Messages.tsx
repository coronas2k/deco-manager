import { Badge, Flex, Stack, Text } from "@chakra-ui/react"
import { Group, Page, SyncStatus } from "@/components/chrome"
import { formatTimestamp } from "@/lib/format"
import type { UiMessage, UiSnapshot } from "@/lib/types"

const READ_ONLY_NOTE =
  "Read-only. Approving requests stays in the Deco mobile app. Its reward-time choices are 0.5 h, 1 h, 2 h, and Unlimited, with 30 minutes preselected."

type MessagesProps = {
  snapshot: UiSnapshot
  refreshing: boolean
  onRefresh: () => void
}

function MessageRow({ message, divided }: { message: UiMessage; divided: boolean }) {
  const title = message.title.trim() || "Message"
  const detail = message.detail.trim()
  const formattedTime = formatTimestamp(message.time_unix)

  return (
    <Flex
      align="center"
      justify="space-between"
      gap="4"
      minH="36px"
      px="3"
      py="2"
      borderBottomWidth={divided ? "1px" : "0"}
      borderColor="border"
    >
      <Stack gap="0.5" minW="0" flex="1">
        <Flex align="center" gap="1.5" minW="0">
          <Text
            fontWeight={message.read ? "normal" : "semibold"}
            truncate
            title={title}
          >
            {title}
          </Text>
          {!message.read ? (
            <Badge variant="subtle" colorPalette="cyan" size="xs" flexShrink={0}>
              Unread
            </Badge>
          ) : null}
        </Flex>
        {detail !== "" ? (
          <Text fontSize="xs" color="fg.muted">
            {detail}
          </Text>
        ) : null}
      </Stack>
      {formattedTime ? (
        <Text
          fontSize="xs"
          color="fg.muted"
          flexShrink={0}
          whiteSpace="nowrap"
          fontVariantNumeric="tabular-nums"
        >
          {formattedTime}
        </Text>
      ) : null}
    </Flex>
  )
}

export function Messages({ snapshot, refreshing, onRefresh }: MessagesProps) {
  const syncStatus = (
    <SyncStatus
      pulledAtUnix={snapshot.pulled_at_unix}
      connected={snapshot.status === "connected"}
      refreshing={refreshing}
      onRefresh={onRefresh}
    />
  )

  if (!snapshot.messages_reported) {
    return (
      <Page title="Messages" trailing={syncStatus}>
        <Stack gap="3">
          <Text color="fg.muted">Not reported</Text>
          <Text fontSize="sm" color="fg.muted">
            {READ_ONLY_NOTE}
          </Text>
        </Stack>
      </Page>
    )
  }

  const count =
    snapshot.message_count === 1
      ? "1 message"
      : `${snapshot.message_count} messages`

  return (
    <Page title="Messages" trailing={syncStatus}>
      <Stack gap="3">
        <Group>
          {snapshot.messages.length === 0 ? (
            <Text px="3" py="3" fontWeight="medium">
              {count}
            </Text>
          ) : (
            snapshot.messages.map((message, index) => (
              <MessageRow
                key={`${message.time_unix}-${index}`}
                message={message}
                divided={index < snapshot.messages.length - 1}
              />
            ))
          )}
        </Group>
        <Text fontSize="sm" color="fg.muted">
          {READ_ONLY_NOTE}
        </Text>
      </Stack>
    </Page>
  )
}
