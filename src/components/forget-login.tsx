import { Show } from "solid-js"
import { Question } from "~/components/parts"
import { Button } from "~/components/ui/button"
import { LOGIN_TEXT } from "~/lib/login-text"
import { useDeco } from "~/state"

/** "Forget saved login", and the question under it. */
export function ForgetLogin() {
  const deco = useDeco()
  return (
    <Show when={deco.login()?.host}>
      <Button type="button" variant="outline" data-opener="forget" onClick={() => deco.ask("forget")}>
        Forget saved login
      </Button>
      <Show when={deco.question() === "forget"}>
        <Question
          text={LOGIN_TEXT.forget}
          action="Forget login"
          cancel="Cancel"
          onAction={() => {
            deco.cancelQuestion()
            void deco.forgetLogin()
          }}
        />
      </Show>
    </Show>
  )
}
