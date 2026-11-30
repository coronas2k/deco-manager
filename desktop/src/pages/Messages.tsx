import { Stack, Text } from "@chakra-ui/react"
import { Group, GroupRow, Page } from "@/components/chrome"
import type { UiSnapshot } from "@/lib/types"

const READ_ONLY_NOTE =
  "Read-only. Approving requests stays in the Deco mobile app. Its reward-time choices are 0.5 h, 1 h, 2 h, and Unlimited, with 30 minutes preselected."

type MessagesProps = {
  snapshot: UiSnapshot
}

export function Messages({ snapshot }: MessagesProps) {
  const count =
    snapshot.message_count === 1
      ? "1 message"
      : `${snapshot.message_count} messages`

  return (
    <Page title="Messages">
      <Stack gap="3">
        <Group>
          {snapshot.messages.length === 0 ? (
            <Text px="3" py="3" fontWeight="medium">
              {count}
            </Text>
          ) : (
            snapshot.messages.map((message, index) => (
              <GroupRow
                key={`${message.time_unix}-${index}`}
                label={message.title.trim() || "Message"}
                value={message.detail.trim() || (message.time_unix > 0 ? String(message.time_unix) : "")}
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
