import { type ComponentProps } from "@solidjs/web"
import { cva, type VariantProps } from "class-variance-authority"
import { omit } from "solid-js"

import { cn } from "~/lib/utils"

// Looks: docs/specifications/ui/04-components.md, C-14. The icon alone takes the status colour.
const alertVariants = cva("flex items-center gap-3 text-left text-foreground *:[svg]:shrink-0", {
  variants: {
    variant: {
      info: "bg-info-surface *:[svg]:text-primary",
      warn: "bg-warn-surface *:[svg]:text-warn",
      danger: "bg-danger-surface *:[svg]:text-destructive"
    }
  },
  defaultVariants: {
    variant: "info"
  }
})

type AlertProps = ComponentProps<"div"> & VariantProps<typeof alertVariants>

const Alert = (props: AlertProps) => {
  const others = omit(props, "class", "variant")
  return (
    <div
      class={cn(alertVariants({ variant: props.variant }), props.class)}
      data-slot="alert"
      // Only a danger interrupts a screen reader.
      role={props.variant === "danger" ? "alert" : "status"}
      {...others}
    />
  )
}

type AlertTitleProps = ComponentProps<"b">

const AlertTitle = (props: AlertTitleProps) => (
  <b
    data-slot="alert-title"
    {...props}
    class={cn("mr-1.5 font-semibold", props.class)}
  />
)

type AlertDescriptionProps = ComponentProps<"div">

const AlertDescription = (props: AlertDescriptionProps) => (
  <div
    data-slot="alert-description"
    {...props}
    class={cn("min-w-0 flex-1", props.class)}
  />
)

type AlertActionProps = ComponentProps<"div">

const AlertAction = (props: AlertActionProps) => (
  <div
    data-slot="alert-action"
    {...props}
    class={cn("shrink-0", props.class)}
  />
)

export {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
  alertVariants,
  type AlertActionProps,
  type AlertDescriptionProps,
  type AlertProps,
  type AlertTitleProps
}
