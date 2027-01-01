import { Log } from "~/components/log"
import { BackButton } from "~/components/parts"

/** Only where there is no menu, and so no Settings to hold the log. */
export const LogPage = () => (
  <div class="page log-area max-w-160">
    <BackButton />
    <h1 tabindex="-1" class="mb-1">
      Log
    </h1>
    <Log />
  </div>
)
