//! High-level client to query and (when explicitly confirmed) configure a
//! TP-Link Deco router locally over TMP-over-SSH.
//!
//! Ported from `pydeco` v0.2.0 (`github.com/mthsg/pydeco`, MIT).
//!
//! Reads are safe. Writes require [`WriteGuard`] with `confirm: true` and, for
//! inferred (not capture-confirmed) opcodes, `allow_unconfirmed: true` as well.

use serde_json::Value;

use crate::opcodes::{self, WriteOp, READ};
use crate::transport::{CallRecord, ConnectOptions, DecoError, DecoTransport};

/// Explicit confirmation guard required for [`DecoClient::set`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WriteGuard {
    /// Must be `true` for any write (writes mutate live router state).
    pub confirm: bool,
    /// Must also be `true` to send an inferred (`confirmed == false`) write opcode.
    pub allow_unconfirmed: bool,
}

impl WriteGuard {
    /// Explicit confirmation for capture-confirmed writes (`confirmed == true`).
    pub const fn confirmed() -> Self {
        Self {
            confirm: true,
            allow_unconfirmed: false,
        }
    }

    /// Explicit confirmation allowing inferred (`confirmed == false`) writes too.
    pub const fn allow_unconfirmed() -> Self {
        Self {
            confirm: true,
            allow_unconfirmed: true,
        }
    }
}

/// Validate a write opcode name and [`WriteGuard`] against `opcodes::WRITE`.
pub fn validate_write(name: &str, guard: WriteGuard) -> Result<&'static WriteOp, DecoError> {
    let spec = opcodes::write_by_name(name)
        .ok_or_else(|| DecoError::UnknownOpcode(format!("unknown write: {name:?}")))?;
    if !guard.confirm {
        return Err(DecoError::WriteRefused(format!(
            "write {name:?} refused: set confirm=true (it changes the router)"
        )));
    }
    if !spec.confirmed && !guard.allow_unconfirmed {
        return Err(DecoError::WriteRefused(format!(
            "write {name:?} not confirmed by capture: set allow_unconfirmed=true to force (format unverified)"
        )));
    }
    Ok(spec)
}

/// High-level TMP-over-SSH client wrapping [`DecoTransport`].
pub struct DecoClient {
    transport: DecoTransport,
}

impl DecoClient {
    /// Connect to `<host>:20001` via SSH and allocate a TMP session token.
    pub fn connect(host: &str, email: &str, password: &str) -> Result<Self, DecoError> {
        let transport = DecoTransport::connect(host, email, password)?;
        Ok(Self { transport })
    }

    /// Connect to `<host>:20001` using custom [`ConnectOptions`] (timeout and
    /// optional `host_key_sha256` pinning).
    pub fn connect_with_options(
        host: &str,
        email: &str,
        password: &str,
        options: &ConnectOptions,
    ) -> Result<Self, DecoError> {
        let transport = DecoTransport::connect_with_options(host, email, password, options)?;
        Ok(Self { transport })
    }

    #[cfg(test)]
    pub(crate) fn from_transport_for_test(transport: DecoTransport) -> Self {
        Self { transport }
    }

    /// Close the underlying SSH tunnel and reap the `ssh` child process.
    pub fn close(&mut self) {
        self.transport.close();
    }

    pub fn host(&self) -> &str {
        self.transport.host()
    }

    pub fn token(&self) -> &str {
        self.transport.token()
    }

    pub fn log(&self) -> &[CallRecord] {
        self.transport.log()
    }

    pub fn take_log(&mut self) -> Vec<CallRecord> {
        self.transport.take_log()
    }

    // ---- reads -------------------------------------------------------------

    /// Read a domain by registry name (from `opcodes::READ`), with optional filter `params`.
    pub fn get(&mut self, name: &str, params: Option<Value>) -> Result<Value, DecoError> {
        let spec = opcodes::read_by_name(name)
            .ok_or_else(|| DecoError::UnknownOpcode(format!("unknown read: {name:?}")))?;
        self.transport.call_with_label(spec.code, spec.name, params)
    }

    /// Read by explicit numeric opcode and static log label (e.g. `"device_list 0x400F"`).
    pub fn get_op(
        &mut self,
        opcode: u16,
        label: &'static str,
        params: Option<Value>,
    ) -> Result<Value, DecoError> {
        self.transport.call_with_label(opcode, label, params)
    }

    /// Escape hatch: invoke an arbitrary numeric opcode directly.
    pub fn raw(&mut self, opcode: u16, params: Option<Value>) -> Result<Value, DecoError> {
        self.transport.call(opcode, params)
    }

    /// Read every domain in `opcodes::READ` (or only those matching `categories`).
    /// Failures are returned per entry without interrupting the sweep.
    pub fn snapshot(
        &mut self,
        categories: Option<&[&str]>,
    ) -> Vec<(&'static str, Result<Value, DecoError>)> {
        let mut out = Vec::new();
        for op in READ {
            if let Some(cats) = categories {
                if !cats.contains(&op.category) {
                    continue;
                }
            }
            let res = self.transport.call_with_label(op.code, op.name, None);
            out.push((op.name, res));
        }
        out
    }

    // ---- common shortcuts --------------------------------------------------

    pub fn get_devices(&mut self) -> Result<Value, DecoError> {
        self.get("device_list", None)
    }

    pub fn get_clients(&mut self, params: Option<Value>) -> Result<Value, DecoError> {
        self.get("client_list", params)
    }

    pub fn get_reservations(&mut self) -> Result<Value, DecoError> {
        self.get("reservations", None)
    }

    pub fn get_dhcp_leases(&mut self) -> Result<Value, DecoError> {
        self.get("dhcp_leases", None)
    }

    pub fn get_system_info(&mut self) -> Result<Value, DecoError> {
        self.get("system_info", None)
    }

    // ---- guarded writes ----------------------------------------------------

    /// Execute a write declared in `opcodes::WRITE` after checking [`WriteGuard`].
    pub fn set(
        &mut self,
        name: &str,
        params: Value,
        guard: WriteGuard,
    ) -> Result<Value, DecoError> {
        let spec = validate_write(name, guard)?;
        self.transport
            .call_with_label(spec.code, spec.name, Some(params))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_write_rejects_unknown_opcode() {
        let err = validate_write("not_a_real_write", WriteGuard::allow_unconfirmed()).unwrap_err();
        assert!(matches!(err, DecoError::UnknownOpcode(_)));
    }

    #[test]
    fn validate_write_refuses_without_confirm() {
        let err = validate_write("upnp_set", WriteGuard::default()).unwrap_err();
        assert!(matches!(err, DecoError::WriteRefused(_)));
        assert!(err.to_string().contains("confirm=true"));
    }

    #[test]
    fn validate_write_refuses_inferred_write_without_allow_unconfirmed() {
        let err = validate_write("reservation_remove", WriteGuard::confirmed()).unwrap_err();
        assert!(matches!(err, DecoError::WriteRefused(_)));
        assert!(err.to_string().contains("allow_unconfirmed=true"));
    }

    #[test]
    fn validate_write_allows_confirmed_write_with_confirm() {
        let spec = validate_write("upnp_set", WriteGuard::confirmed()).unwrap();
        assert_eq!(spec.code, 0x424B);
        assert!(spec.confirmed);
    }

    #[test]
    fn validate_write_allows_inferred_write_with_both_flags() {
        let spec = validate_write("operation_mode_set", WriteGuard::allow_unconfirmed()).unwrap();
        assert_eq!(spec.code, 0x40A1);
        assert!(!spec.confirmed);
    }

    #[test]
    fn read_lookup_matches_known_and_unknown_names() {
        assert_eq!(opcodes::read_by_name("device_list").unwrap().code, 0x400F);
        assert_eq!(opcodes::read_by_name("client_list").unwrap().code, 0x4012);
        assert!(opcodes::read_by_name("does_not_exist").is_none());
    }
}
