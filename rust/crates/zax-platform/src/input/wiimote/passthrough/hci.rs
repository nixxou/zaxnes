//! The HCI commands and events the passthrough stack uses (lot WIIMOTE, W4), as the Bluetooth
//! core specification defines them; a USB Bluetooth adapter takes the commands by control
//! transfer and gives the events on its interrupt endpoint, without any further framing.

use super::link_keys::{Address, LinkKey};

/// `HCI_Reset`.
pub const RESET: u16 = 0x0c03;
/// `HCI_Read_BD_ADDR`.
pub const READ_BD_ADDR: u16 = 0x1009;
/// `HCI_Write_Local_Name`.
pub const WRITE_LOCAL_NAME: u16 = 0x0c13;
/// `HCI_Write_Class_of_Device`.
pub const WRITE_CLASS_OF_DEVICE: u16 = 0x0c24;
/// `HCI_Write_Page_Timeout`.
pub const WRITE_PAGE_TIMEOUT: u16 = 0x0c18;
/// `HCI_Write_Scan_Enable`.
pub const WRITE_SCAN_ENABLE: u16 = 0x0c1a;
/// `HCI_Delete_Stored_Link_Key`.
pub const DELETE_STORED_LINK_KEY: u16 = 0x0c12;
/// `HCI_Write_Stored_Link_Key`.
pub const WRITE_STORED_LINK_KEY: u16 = 0x0c11;
/// `HCI_Inquiry`.
pub const INQUIRY: u16 = 0x0401;
/// `HCI_Create_Connection`.
pub const CREATE_CONNECTION: u16 = 0x0405;
/// `HCI_Accept_Connection_Request`.
pub const ACCEPT_CONNECTION: u16 = 0x0409;
/// `HCI_Link_Key_Request_Reply`.
pub const LINK_KEY_REPLY: u16 = 0x040b;
/// `HCI_Link_Key_Request_Negative_Reply`.
pub const LINK_KEY_NEGATIVE_REPLY: u16 = 0x040c;
/// `HCI_PIN_Code_Request_Reply`.
pub const PIN_CODE_REPLY: u16 = 0x040d;
/// `HCI_PIN_Code_Request_Negative_Reply`.
pub const PIN_CODE_NEGATIVE_REPLY: u16 = 0x040e;
/// `HCI_Authentication_Requested`.
pub const AUTHENTICATION_REQUESTED: u16 = 0x0411;
/// `HCI_Disconnect`.
pub const DISCONNECT: u16 = 0x0406;

/// How many keys one `HCI_Write_Stored_Link_Key` carries at most (as Dolphin sends them).
pub const KEYS_PER_WRITE: usize = 11;

/// A command: its opcode, the length of its parameters, the parameters.
#[must_use]
pub fn command(opcode: u16, parameters: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(3 + parameters.len());
    packet.extend_from_slice(&opcode.to_le_bytes());
    packet.push(u8::try_from(parameters.len()).unwrap_or(u8::MAX));
    packet.extend_from_slice(parameters);
    packet
}

/// `HCI_Write_Local_Name`: `name`, padded to 248 bytes.
#[must_use]
pub fn write_local_name(name: &str) -> Vec<u8> {
    let mut parameters = [0u8; 248];
    let bytes = name.as_bytes();
    let length = bytes.len().min(247);
    parameters[..length].copy_from_slice(&bytes[..length]);
    command(WRITE_LOCAL_NAME, &parameters)
}

/// `HCI_Write_Stored_Link_Key` for up to [`KEYS_PER_WRITE`] of `keys`.
#[must_use]
pub fn write_stored_link_keys(keys: &[(Address, LinkKey)]) -> Vec<u8> {
    let keys = &keys[..keys.len().min(KEYS_PER_WRITE)];
    let mut parameters = vec![u8::try_from(keys.len()).unwrap_or(0)];
    for (address, key) in keys {
        parameters.extend_from_slice(address);
        parameters.extend_from_slice(key);
    }
    command(WRITE_STORED_LINK_KEY, &parameters)
}

/// `HCI_Create_Connection` to `address`: DM1/DH1/DM3/DH3/DM5/DH5 packets, page scan R1, no
/// clock offset, role switch allowed.
#[must_use]
pub fn create_connection(address: Address) -> Vec<u8> {
    let mut parameters = address.to_vec();
    parameters.extend_from_slice(&[0x18, 0xcc, 0x01, 0x00, 0x00, 0x00, 0x01]);
    command(CREATE_CONNECTION, &parameters)
}

/// `HCI_PIN_Code_Request_Reply` to `address` with the six bytes `pin`.
#[must_use]
pub fn pin_code_reply(address: Address, pin: Address) -> Vec<u8> {
    let mut parameters = address.to_vec();
    parameters.push(6);
    parameters.extend_from_slice(&pin);
    parameters.extend_from_slice(&[0; 10]);
    command(PIN_CODE_REPLY, &parameters)
}

/// `HCI_Link_Key_Request_Reply` to `address` with `key`.
#[must_use]
pub fn link_key_reply(address: Address, key: LinkKey) -> Vec<u8> {
    let mut parameters = address.to_vec();
    parameters.extend_from_slice(&key);
    command(LINK_KEY_REPLY, &parameters)
}

/// The event code of `Inquiry_Complete`.
pub const EV_INQUIRY_COMPLETE: u8 = 0x01;
/// `Inquiry_Result`.
pub const EV_INQUIRY_RESULT: u8 = 0x02;
/// `Connection_Complete`.
pub const EV_CONNECTION_COMPLETE: u8 = 0x03;
/// `Connection_Request`.
pub const EV_CONNECTION_REQUEST: u8 = 0x04;
/// `Disconnection_Complete`.
pub const EV_DISCONNECTION_COMPLETE: u8 = 0x05;
/// `Authentication_Complete`.
pub const EV_AUTHENTICATION_COMPLETE: u8 = 0x06;
/// `Command_Complete`.
pub const EV_COMMAND_COMPLETE: u8 = 0x0e;
/// `Command_Status`.
pub const EV_COMMAND_STATUS: u8 = 0x0f;
/// `PIN_Code_Request`.
pub const EV_PIN_CODE_REQUEST: u8 = 0x16;
/// `Link_Key_Request`.
pub const EV_LINK_KEY_REQUEST: u8 = 0x17;
/// `Link_Key_Notification`.
pub const EV_LINK_KEY_NOTIFICATION: u8 = 0x18;

/// An event the stack acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A command finished: its opcode and its return parameters (status first).
    CommandComplete(u16, Vec<u8>),
    /// A command was taken (or refused, `status` not 0).
    CommandStatus { status: u8, opcode: u16 },
    /// A device found by an inquiry.
    InquiryResult(Address),
    /// The inquiry is over.
    InquiryComplete,
    /// A device pages the adapter.
    ConnectionRequest { address: Address, class: [u8; 3] },
    /// A link is up (`status` 0) or failed.
    ConnectionComplete {
        status: u8,
        handle: u16,
        address: Address,
    },
    /// A link is down.
    Disconnected { handle: u16 },
    /// The authentication of a link is over.
    AuthenticationComplete { status: u8, handle: u16 },
    /// The adapter asks for the key of `address`.
    LinkKeyRequest(Address),
    /// The adapter asks for the PIN of `address`.
    PinCodeRequest(Address),
    /// A new key for `address`.
    LinkKeyNotification(Address, LinkKey),
    /// Any other event, by its code.
    Other(u8),
}

fn address_at(bytes: &[u8], at: usize) -> Option<Address> {
    bytes.get(at..at + 6)?.try_into().ok()
}

fn word_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// The event `packet` (code, length, parameters).
#[must_use]
pub fn event(packet: &[u8]) -> Option<Event> {
    let (&code, rest) = packet.split_first()?;
    let (&length, parameters) = rest.split_first()?;
    let parameters = parameters.get(..usize::from(length))?;
    Some(match code {
        EV_COMMAND_COMPLETE => Event::CommandComplete(
            word_at(parameters, 1)?,
            parameters.get(3..).unwrap_or_default().to_vec(),
        ),
        EV_COMMAND_STATUS => Event::CommandStatus {
            status: *parameters.first()?,
            opcode: word_at(parameters, 2)?,
        },
        EV_INQUIRY_RESULT => Event::InquiryResult(address_at(parameters, 1)?),
        EV_INQUIRY_COMPLETE => Event::InquiryComplete,
        EV_CONNECTION_REQUEST => Event::ConnectionRequest {
            address: address_at(parameters, 0)?,
            class: parameters.get(6..9)?.try_into().ok()?,
        },
        EV_CONNECTION_COMPLETE => Event::ConnectionComplete {
            status: *parameters.first()?,
            handle: word_at(parameters, 1)? & 0x0fff,
            address: address_at(parameters, 3)?,
        },
        EV_DISCONNECTION_COMPLETE => Event::Disconnected {
            handle: word_at(parameters, 1)? & 0x0fff,
        },
        EV_AUTHENTICATION_COMPLETE => Event::AuthenticationComplete {
            status: *parameters.first()?,
            handle: word_at(parameters, 1)? & 0x0fff,
        },
        EV_LINK_KEY_REQUEST => Event::LinkKeyRequest(address_at(parameters, 0)?),
        EV_PIN_CODE_REQUEST => Event::PinCodeRequest(address_at(parameters, 0)?),
        EV_LINK_KEY_NOTIFICATION => Event::LinkKeyNotification(
            address_at(parameters, 0)?,
            parameters.get(6..22)?.try_into().ok()?,
        ),
        other => Event::Other(other),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_and_events_have_the_specified_bytes() {
        assert_eq!(command(RESET, &[]), vec![0x03, 0x0c, 0x00]);
        let keys = write_stored_link_keys(&[([1, 2, 3, 4, 5, 6], [9; 16])]);
        assert_eq!(&keys[..4], &[0x11, 0x0c, 23, 1]);
        assert_eq!(write_local_name("Zaxnes").len(), 3 + 248);
        assert_eq!(pin_code_reply([1; 6], [2; 6]).len(), 3 + 23);
        assert_eq!(
            event(&[0x0e, 0x0a, 0x01, 0x09, 0x10, 0x00, 1, 2, 3, 4, 5, 6]),
            Some(Event::CommandComplete(
                READ_BD_ADDR,
                vec![0, 1, 2, 3, 4, 5, 6]
            ))
        );
        assert_eq!(
            event(&[0x04, 0x0a, 1, 2, 3, 4, 5, 6, 0x04, 0x25, 0x00, 0x01]),
            Some(Event::ConnectionRequest {
                address: [1, 2, 3, 4, 5, 6],
                class: [0x04, 0x25, 0x00]
            })
        );
        assert_eq!(
            event(&[0x03, 0x0b, 0x00, 0x2a, 0x00, 1, 2, 3, 4, 5, 6, 0x01, 0x00]),
            Some(Event::ConnectionComplete {
                status: 0,
                handle: 0x2a,
                address: [1, 2, 3, 4, 5, 6]
            })
        );
        assert_eq!(event(&[0x0e, 0x09, 0x01]), None);
    }
}
