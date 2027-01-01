import { onWeb } from "~/lib/platform"

/** Where the login is kept. In a browser that is not this device. */
export const LOGIN_TEXT = onWeb
  ? {
      saved: "Kept on the server. Leave the password blank to use it.",
      typed: "Used only to sign in. Kept in the server's memory, never saved.",
      forget: "The address, email and password are removed from the server. You will need the password to connect again.",
    }
  : {
      saved: "Saved on this device. Leave the password blank to use it.",
      typed: "Used only to sign in. Stored in this device's secure storage.",
      forget: "The address, email and password are removed from this device. You will need the password to connect again.",
    }
/** The server never reports this, so it does not speak of another device there. */
export const CANNOT_SAVE = "This device cannot save the password. You will need it again next time."
