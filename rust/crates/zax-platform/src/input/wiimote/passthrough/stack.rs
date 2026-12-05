//! The minimal Bluetooth host stack of the passthrough (lot WIIMOTE, W4): what the Wii's own
//! system does on its Bluetooth module (libogc's lwBT `bte.c` shows the same steps), enough for
//! Wii Remotes and nothing else. It brings the adapter up, keeps the pairings in it, accepts a
//! paired remote that pages it, pairs a new one with the SYNC button (inquiry, connection, PIN =
//! the adapter's address), opens the two HID channels (L2CAP PSM 0x11 and 0x13) and carries the
//! HID reports.
//!
//! A plain state machine, as [`crate::input::wiimote::Remote`] is: the USB transport feeds it the
//! adapter's events and ACL packets and sends what it queues (commands by control transfer, ACL
//! packets on the bulk endpoint). Not handled yet: ACL flow control (the remotes' traffic is
//! small), fragmented ACL packets, a -TR remote that opens its data channel before the
//! authentication is over (it is answered at once).

use std::collections::VecDeque;

use super::hci::{self, Event};
use super::link_keys::{remember, Address, LinkKey};

/// The HID control channel.
pub const PSM_CONTROL: u16 = 0x11;
/// The HID data channel.
pub const PSM_DATA: u16 = 0x13;

/// The L2CAP signalling channel.
const CID_SIGNALLING: u16 = 0x0001;
/// The first channel id the stack gives its own ends.
const FIRST_LOCAL_CID: u16 = 0x0040;

const SIG_CONNECTION_REQUEST: u8 = 0x02;
const SIG_CONNECTION_RESPONSE: u8 = 0x03;
const SIG_CONFIGURATION_REQUEST: u8 = 0x04;
const SIG_CONFIGURATION_RESPONSE: u8 = 0x05;
const SIG_DISCONNECTION_REQUEST: u8 = 0x06;
const SIG_DISCONNECTION_RESPONSE: u8 = 0x07;

/// The HID transaction header of an input report (DATA, input).
const HID_INPUT: u8 = 0xa1;
/// The HID transaction header of an output report (DATA, output).
const HID_OUTPUT: u8 = 0xa2;

/// What the stack tells the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackEvent {
    /// The adapter is up; its address.
    Ready(Address),
    /// A remote's two channels are open: it can be driven.
    RemoteConnected { handle: u16, address: Address },
    /// A remote went away.
    RemoteDisconnected { handle: u16 },
    /// An input report of a remote, report id first.
    HidInput { handle: u16, report: Vec<u8> },
    /// A remote was paired: the keys changed and should be saved.
    KeysChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Channel {
    psm: u16,
    local: u16,
    remote: u16,
    /// Whether the remote accepted our configuration.
    ours_done: bool,
    /// Whether we accepted the remote's.
    theirs_done: bool,
    /// The identifier of our configuration request.
    request_id: u8,
}

impl Channel {
    const fn open(&self) -> bool {
        self.ours_done && self.theirs_done
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Link {
    handle: u16,
    address: Address,
    /// Whether the stack paged the remote (a SYNC pairing): it then opens the channels.
    outgoing: bool,
    channels: Vec<Channel>,
    announced: bool,
}

/// The stack.
#[derive(Debug, Clone, Default)]
pub struct Stack {
    commands: VecDeque<Vec<u8>>,
    waiting_command: bool,
    out_commands: Vec<Vec<u8>>,
    out_acl: Vec<Vec<u8>>,
    events: Vec<StackEvent>,
    address: Option<Address>,
    keys: Vec<(Address, LinkKey)>,
    links: Vec<Link>,
    /// The remotes found by the SYNC inquiry, paired with the adapter's address as their PIN.
    pairing: Vec<Address>,
    next_cid: u16,
    next_id: u8,
}

impl Stack {
    /// A stack for an adapter that keeps `keys`: the bring-up is queued.
    #[must_use]
    pub fn new(keys: Vec<(Address, LinkKey)>) -> Self {
        let mut stack = Self {
            keys,
            next_cid: FIRST_LOCAL_CID,
            next_id: 1,
            ..Self::default()
        };
        stack.queue(hci::command(hci::RESET, &[]));
        stack.queue(hci::command(hci::READ_BD_ADDR, &[]));
        stack.queue(hci::write_local_name("Zaxnes"));
        stack.queue(hci::command(
            hci::WRITE_CLASS_OF_DEVICE,
            &[0x04, 0x02, 0x40],
        ));
        stack.queue(hci::command(
            hci::WRITE_PAGE_TIMEOUT,
            &0x2000u16.to_le_bytes(),
        ));
        // Some adapters forget their keys on a reset (Dolphin): they are written again.
        let mut delete_all = vec![0u8; 6];
        delete_all.push(1);
        stack.queue(hci::command(hci::DELETE_STORED_LINK_KEY, &delete_all));
        for chunk in stack.keys.clone().chunks(hci::KEYS_PER_WRITE) {
            stack.queue(hci::write_stored_link_keys(chunk));
        }
        // Page scan: a paired remote pages the adapter when a button is pressed.
        stack.queue(hci::command(hci::WRITE_SCAN_ENABLE, &[0x02]));
        stack.pump();
        stack
    }

    /// The pairings, to be saved after [`StackEvent::KeysChanged`].
    #[must_use]
    pub fn keys(&self) -> &[(Address, LinkKey)] {
        &self.keys
    }

    /// The commands to send now, in order (control transfers).
    pub fn take_commands(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.out_commands)
    }

    /// The ACL packets to send now, in order (bulk endpoint).
    pub fn take_acl(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.out_acl)
    }

    /// What happened since the last call.
    pub fn take_events(&mut self) -> Vec<StackEvent> {
        std::mem::take(&mut self.events)
    }

    /// The SYNC button: looks for remotes whose own SYNC button is pressed, for about ten
    /// seconds, and pairs those it finds.
    pub fn sync(&mut self) {
        // The general inquiry access code, 8 x 1.28 s, as many answers as come.
        self.queue(hci::command(hci::INQUIRY, &[0x33, 0x8b, 0x9e, 0x08, 0x00]));
        self.pump();
    }

    /// Ends the link of every remote, which switches it off (its pairing is kept): the
    /// commands are to be sent at once, the adapter being about to be let go; they do not wait
    /// for their turn.
    pub fn turn_off_all(&mut self) {
        for link in &self.links {
            let [low, high] = link.handle.to_le_bytes();
            // The reason: the remote user ended the connection.
            self.out_commands
                .push(hci::command(hci::DISCONNECT, &[low, high, 0x13]));
        }
    }

    /// Sends an output report (report id first) to the remote of `handle`.
    pub fn send_hid(&mut self, handle: u16, report: &[u8]) {
        let Some(remote) = self
            .links
            .iter()
            .find(|link| link.handle == handle)
            .and_then(|link| link.channels.iter().find(|channel| channel.psm == PSM_DATA))
            .map(|channel| channel.remote)
        else {
            return;
        };
        let mut payload = Vec::with_capacity(report.len() + 1);
        payload.push(HID_OUTPUT);
        payload.extend_from_slice(report);
        self.send_l2cap(handle, remote, &payload);
    }

    fn queue(&mut self, command: Vec<u8>) {
        self.commands.push_back(command);
    }

    /// Sends the next command when the adapter takes one.
    fn pump(&mut self) {
        if self.waiting_command {
            return;
        }
        if let Some(command) = self.commands.pop_front() {
            self.out_commands.push(command);
            self.waiting_command = true;
        }
    }

    /// One HCI event from the adapter.
    pub fn feed_event(&mut self, packet: &[u8]) {
        let Some(event) = hci::event(packet) else {
            return;
        };
        match event {
            Event::CommandComplete(opcode, parameters) => {
                self.waiting_command = false;
                if opcode == hci::READ_BD_ADDR && parameters.first() == Some(&0) {
                    if let Some(address) = parameters.get(1..7).and_then(|a| a.try_into().ok()) {
                        self.address = Some(address);
                    }
                }
                if opcode == hci::WRITE_SCAN_ENABLE {
                    if let Some(address) = self.address {
                        self.events.push(StackEvent::Ready(address));
                    }
                }
            }
            Event::CommandStatus { .. } => self.waiting_command = false,
            Event::InquiryResult(address) => {
                if !self.pairing.contains(&address)
                    && !self.links.iter().any(|link| link.address == address)
                {
                    self.pairing.push(address);
                    self.queue(hci::create_connection(address));
                }
            }
            Event::ConnectionRequest { address, .. } => {
                let mut parameters = address.to_vec();
                // Become the master, as the Wii does.
                parameters.push(0x00);
                self.queue(hci::command(hci::ACCEPT_CONNECTION, &parameters));
            }
            Event::ConnectionComplete {
                status,
                handle,
                address,
            } => {
                if status == 0 {
                    self.links.retain(|link| link.handle != handle);
                    self.links.push(Link {
                        handle,
                        address,
                        outgoing: self.pairing.contains(&address),
                        channels: Vec::new(),
                        announced: false,
                    });
                    self.queue(hci::command(
                        hci::AUTHENTICATION_REQUESTED,
                        &handle.to_le_bytes(),
                    ));
                } else {
                    self.pairing.retain(|known| *known != address);
                }
            }
            Event::LinkKeyRequest(address) => {
                match self.keys.iter().find(|(known, _)| *known == address) {
                    Some((_, key)) => self.queue(hci::link_key_reply(address, *key)),
                    None => self.queue(hci::command(hci::LINK_KEY_NEGATIVE_REPLY, &address)),
                }
            }
            Event::PinCodeRequest(address) => match self.address {
                Some(host) if self.pairing.contains(&address) => {
                    self.queue(hci::pin_code_reply(address, host));
                }
                _ => self.queue(hci::command(hci::PIN_CODE_NEGATIVE_REPLY, &address)),
            },
            Event::LinkKeyNotification(address, key) => {
                remember(&mut self.keys, address, key);
                self.events.push(StackEvent::KeysChanged);
            }
            Event::AuthenticationComplete { status, handle } => {
                let opens = self
                    .links
                    .iter()
                    .any(|link| link.handle == handle && link.outgoing);
                if status == 0 && opens {
                    self.open_channel(handle, PSM_CONTROL);
                }
            }
            Event::Disconnected { handle } => {
                if let Some(index) = self.links.iter().position(|link| link.handle == handle) {
                    let link = self.links.remove(index);
                    self.pairing.retain(|known| *known != link.address);
                    if link.announced {
                        self.events.push(StackEvent::RemoteDisconnected { handle });
                    }
                }
            }
            Event::InquiryComplete | Event::Other(_) => {}
        }
        self.pump();
    }

    /// One ACL packet from the adapter.
    pub fn feed_acl(&mut self, packet: &[u8]) {
        let Some(header) = packet.get(..4) else {
            return;
        };
        let handle = u16::from_le_bytes([header[0], header[1]]) & 0x0fff;
        let Some(frame) = packet.get(4..) else {
            return;
        };
        let Some(length) = frame
            .get(..2)
            .map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])))
        else {
            return;
        };
        let Some(cid) = frame.get(2..4).map(|b| u16::from_le_bytes([b[0], b[1]])) else {
            return;
        };
        let Some(payload) = frame.get(4..4 + length) else {
            return;
        };
        if cid == CID_SIGNALLING {
            self.on_signalling(handle, payload);
            return;
        }
        let data_channel = self
            .links
            .iter()
            .find(|link| link.handle == handle)
            .and_then(|link| link.channels.iter().find(|channel| channel.local == cid))
            .is_some_and(|channel| channel.psm == PSM_DATA);
        // The header of an input report is 0xa1; the remote tried on hardware (2026-12-05, the
        // Wii's own module) sent 0x00 in its place, for a reason not understood: both are taken.
        if let (true, Some((&(HID_INPUT | 0x00), report))) = (data_channel, payload.split_first()) {
            self.events.push(StackEvent::HidInput {
                handle,
                report: report.to_vec(),
            });
        }
    }

    fn take_id(&mut self) -> u8 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        id
    }

    fn take_cid(&mut self) -> u16 {
        let cid = self.next_cid;
        self.next_cid = self.next_cid.wrapping_add(1).max(FIRST_LOCAL_CID);
        cid
    }

    fn send_l2cap(&mut self, handle: u16, cid: u16, payload: &[u8]) {
        let mut packet = Vec::with_capacity(8 + payload.len());
        // First automatically flushable packet.
        packet.extend_from_slice(&(handle | 0x2000).to_le_bytes());
        packet.extend_from_slice(&u16::try_from(payload.len() + 4).unwrap_or(0).to_le_bytes());
        packet.extend_from_slice(&u16::try_from(payload.len()).unwrap_or(0).to_le_bytes());
        packet.extend_from_slice(&cid.to_le_bytes());
        packet.extend_from_slice(payload);
        self.out_acl.push(packet);
    }

    fn signal(&mut self, handle: u16, code: u8, id: u8, data: &[u8]) {
        let mut payload = vec![code, id];
        payload.extend_from_slice(&u16::try_from(data.len()).unwrap_or(0).to_le_bytes());
        payload.extend_from_slice(data);
        self.send_l2cap(handle, CID_SIGNALLING, &payload);
    }

    fn link_mut(&mut self, handle: u16) -> Option<&mut Link> {
        self.links.iter_mut().find(|link| link.handle == handle)
    }

    /// The stack opens `psm` to the remote (a remote it paired itself).
    fn open_channel(&mut self, handle: u16, psm: u16) {
        let local = self.take_cid();
        let id = self.take_id();
        let Some(link) = self.link_mut(handle) else {
            return;
        };
        link.channels.push(Channel {
            psm,
            local,
            remote: 0,
            ours_done: false,
            theirs_done: false,
            request_id: id,
        });
        let mut data = psm.to_le_bytes().to_vec();
        data.extend_from_slice(&local.to_le_bytes());
        self.signal(handle, SIG_CONNECTION_REQUEST, id, &data);
    }

    /// Sends our configuration of `local` (no option: the default MTU of 672 suits).
    fn configure(&mut self, handle: u16, local: u16) {
        let id = self.take_id();
        let Some(channel) = self.link_mut(handle).and_then(|link| {
            link.channels
                .iter_mut()
                .find(|channel| channel.local == local)
        }) else {
            return;
        };
        channel.request_id = id;
        let remote = channel.remote;
        let mut data = remote.to_le_bytes().to_vec();
        data.extend_from_slice(&0u16.to_le_bytes());
        self.signal(handle, SIG_CONFIGURATION_REQUEST, id, &data);
    }

    fn on_signalling(&mut self, handle: u16, payload: &[u8]) {
        let [code, id, low, high, data @ ..] = payload else {
            return;
        };
        let data = data
            .get(..usize::from(u16::from_le_bytes([*low, *high])))
            .unwrap_or(data);
        let word = |at: usize| {
            data.get(at..at + 2)
                .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
        };
        match *code {
            SIG_CONNECTION_REQUEST => {
                let (psm, remote) = (word(0), word(2));
                let local = self.take_cid();
                let Some(link) = self.link_mut(handle) else {
                    return;
                };
                link.channels.retain(|channel| channel.psm != psm);
                link.channels.push(Channel {
                    psm,
                    local,
                    remote,
                    ours_done: false,
                    theirs_done: false,
                    request_id: 0,
                });
                let mut answer = local.to_le_bytes().to_vec();
                answer.extend_from_slice(&remote.to_le_bytes());
                // Success, no further information.
                answer.extend_from_slice(&[0, 0, 0, 0]);
                self.signal(handle, SIG_CONNECTION_RESPONSE, *id, &answer);
                self.configure(handle, local);
            }
            SIG_CONNECTION_RESPONSE => {
                let (remote, local, result) = (word(0), word(2), word(4));
                if result != 0 {
                    return;
                }
                let Some(channel) = self.link_mut(handle).and_then(|link| {
                    link.channels
                        .iter_mut()
                        .find(|channel| channel.local == local)
                }) else {
                    return;
                };
                channel.remote = remote;
                self.configure(handle, local);
            }
            SIG_CONFIGURATION_REQUEST => {
                let local = word(0);
                let Some(channel) = self.link_mut(handle).and_then(|link| {
                    link.channels
                        .iter_mut()
                        .find(|channel| channel.local == local)
                }) else {
                    return;
                };
                channel.theirs_done = true;
                let remote = channel.remote;
                // Accepted as asked: the source id, no continuation, success.
                let mut answer = remote.to_le_bytes().to_vec();
                answer.extend_from_slice(&[0, 0, 0, 0]);
                self.signal(handle, SIG_CONFIGURATION_RESPONSE, *id, &answer);
                self.after_configuration(handle);
            }
            SIG_CONFIGURATION_RESPONSE => {
                if word(4) != 0 {
                    return;
                }
                let Some(channel) = self.link_mut(handle).and_then(|link| {
                    link.channels
                        .iter_mut()
                        .find(|channel| channel.request_id == *id)
                }) else {
                    return;
                };
                channel.ours_done = true;
                self.after_configuration(handle);
            }
            SIG_DISCONNECTION_REQUEST => {
                let (local, remote) = (word(0), word(2));
                if let Some(link) = self.link_mut(handle) {
                    link.channels.retain(|channel| channel.local != local);
                }
                let mut answer = local.to_le_bytes().to_vec();
                answer.extend_from_slice(&remote.to_le_bytes());
                self.signal(handle, SIG_DISCONNECTION_RESPONSE, *id, &answer);
            }
            _ => {}
        }
    }

    /// A channel finished configuring: the stack opens the data channel after the control one
    /// (a remote it paired), and says the remote is there once both are open.
    fn after_configuration(&mut self, handle: u16) {
        let Some(link) = self.links.iter().find(|link| link.handle == handle) else {
            return;
        };
        let open = |psm: u16| {
            link.channels
                .iter()
                .any(|channel| channel.psm == psm && channel.open())
        };
        let has_data = link.channels.iter().any(|channel| channel.psm == PSM_DATA);
        let (control, data, outgoing, announced, address) = (
            open(PSM_CONTROL),
            open(PSM_DATA),
            link.outgoing,
            link.announced,
            link.address,
        );
        if control && outgoing && !has_data {
            self.open_channel(handle, PSM_DATA);
        }
        if control && data && !announced {
            if let Some(link) = self.link_mut(handle) {
                link.announced = true;
            }
            self.events
                .push(StackEvent::RemoteConnected { handle, address });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REMOTE: Address = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66];
    const HOST: Address = [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];
    const HANDLE: u16 = 0x002a;

    fn complete(opcode: u16, parameters: &[u8]) -> Vec<u8> {
        let mut event = vec![hci::EV_COMMAND_COMPLETE, 0, 1];
        event.extend_from_slice(&opcode.to_le_bytes());
        event.extend_from_slice(parameters);
        event[1] = u8::try_from(event.len() - 2).unwrap_or(0);
        event
    }

    fn status(opcode: u16) -> Vec<u8> {
        let mut event = vec![hci::EV_COMMAND_STATUS, 4, 0, 1];
        event.extend_from_slice(&opcode.to_le_bytes());
        event
    }

    fn opcode(command: &[u8]) -> u16 {
        u16::from_le_bytes([command[0], command[1]])
    }

    /// Answers every command the stack sends until none is left; returns their opcodes.
    fn answer_all(stack: &mut Stack) -> Vec<u16> {
        let mut seen = Vec::new();
        loop {
            let commands = stack.take_commands();
            if commands.is_empty() {
                return seen;
            }
            for command in commands {
                let code = opcode(&command);
                seen.push(code);
                let reply = match code {
                    hci::READ_BD_ADDR => {
                        let mut parameters = vec![0];
                        parameters.extend_from_slice(&HOST);
                        complete(code, &parameters)
                    }
                    hci::ACCEPT_CONNECTION
                    | hci::AUTHENTICATION_REQUESTED
                    | hci::CREATE_CONNECTION
                    | hci::INQUIRY => status(code),
                    _ => complete(code, &[0]),
                };
                stack.feed_event(&reply);
            }
        }
    }

    fn acl(cid: u16, payload: &[u8]) -> Vec<u8> {
        let mut packet = (HANDLE | 0x2000).to_le_bytes().to_vec();
        packet.extend_from_slice(&u16::try_from(payload.len() + 4).unwrap_or(0).to_le_bytes());
        packet.extend_from_slice(&u16::try_from(payload.len()).unwrap_or(0).to_le_bytes());
        packet.extend_from_slice(&cid.to_le_bytes());
        packet.extend_from_slice(payload);
        packet
    }

    fn signal(code: u8, id: u8, data: &[u8]) -> Vec<u8> {
        let mut payload = vec![code, id];
        payload.extend_from_slice(&u16::try_from(data.len()).unwrap_or(0).to_le_bytes());
        payload.extend_from_slice(data);
        acl(CID_SIGNALLING, &payload)
    }

    /// The signalling packets the stack sent: code, identifier, data.
    fn sent_signals(stack: &mut Stack) -> Vec<(u8, u8, Vec<u8>)> {
        stack
            .take_acl()
            .into_iter()
            .filter(|packet| packet.get(6..8) == Some(&[1, 0]))
            .map(|packet| (packet[8], packet[9], packet[12..].to_vec()))
            .collect()
    }

    fn words(data: &[u8]) -> Vec<u16> {
        data.chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect()
    }

    #[test]
    fn the_adapter_comes_up_with_its_keys() {
        let mut stack = Stack::new(vec![(REMOTE, [7; 16])]);
        let seen = answer_all(&mut stack);
        assert_eq!(
            seen,
            vec![
                hci::RESET,
                hci::READ_BD_ADDR,
                hci::WRITE_LOCAL_NAME,
                hci::WRITE_CLASS_OF_DEVICE,
                hci::WRITE_PAGE_TIMEOUT,
                hci::DELETE_STORED_LINK_KEY,
                hci::WRITE_STORED_LINK_KEY,
                hci::WRITE_SCAN_ENABLE,
            ]
        );
        assert_eq!(stack.take_events(), vec![StackEvent::Ready(HOST)]);
    }

    #[test]
    fn a_paired_remote_reconnects_and_its_reports_flow() {
        let mut stack = Stack::new(vec![(REMOTE, [7; 16])]);
        answer_all(&mut stack);
        stack.take_events();
        // The remote pages the adapter.
        let mut request = vec![hci::EV_CONNECTION_REQUEST, 10];
        request.extend_from_slice(&REMOTE);
        request.extend_from_slice(&[0x04, 0x25, 0x00, 0x01]);
        stack.feed_event(&request);
        assert_eq!(answer_all(&mut stack), vec![hci::ACCEPT_CONNECTION]);
        let mut up = vec![hci::EV_CONNECTION_COMPLETE, 11, 0];
        up.extend_from_slice(&HANDLE.to_le_bytes());
        up.extend_from_slice(&REMOTE);
        up.extend_from_slice(&[1, 0]);
        stack.feed_event(&up);
        assert_eq!(answer_all(&mut stack), vec![hci::AUTHENTICATION_REQUESTED]);
        let mut key_request = vec![hci::EV_LINK_KEY_REQUEST, 6];
        key_request.extend_from_slice(&REMOTE);
        stack.feed_event(&key_request);
        let commands = stack.take_commands();
        assert_eq!(opcode(&commands[0]), hci::LINK_KEY_REPLY);
        assert_eq!(&commands[0][9..25], &[7; 16]);
        stack.feed_event(&complete(hci::LINK_KEY_REPLY, &[0]));

        // The remote opens its control channel (its id 0x0060), then its data one (0x0061).
        for (psm, theirs) in [(PSM_CONTROL, 0x0060u16), (PSM_DATA, 0x0061)] {
            let mut data = psm.to_le_bytes().to_vec();
            data.extend_from_slice(&theirs.to_le_bytes());
            stack.feed_acl(&signal(SIG_CONNECTION_REQUEST, 9, &data));
            let sent = sent_signals(&mut stack);
            assert_eq!(sent[0].0, SIG_CONNECTION_RESPONSE);
            let ours = words(&sent[0].2)[0];
            assert_eq!(words(&sent[0].2)[1], theirs);
            assert_eq!(sent[1].0, SIG_CONFIGURATION_REQUEST);
            assert_eq!(words(&sent[1].2)[0], theirs);
            let our_request = sent[1].1;
            // The remote configures its end, then accepts ours.
            let mut config = ours.to_le_bytes().to_vec();
            config.extend_from_slice(&[0, 0]);
            stack.feed_acl(&signal(SIG_CONFIGURATION_REQUEST, 10, &config));
            let sent = sent_signals(&mut stack);
            assert_eq!(sent[0].0, SIG_CONFIGURATION_RESPONSE);
            let mut accept = theirs.to_le_bytes().to_vec();
            accept.extend_from_slice(&[0, 0, 0, 0]);
            stack.feed_acl(&signal(SIG_CONFIGURATION_RESPONSE, our_request, &accept));
        }
        assert_eq!(
            stack.take_events(),
            vec![StackEvent::RemoteConnected {
                handle: HANDLE,
                address: REMOTE
            }]
        );

        // An input report on the data channel; an output report back on it.
        stack.feed_acl(&acl(0x0041, &[0xa1, 0x30, 0x00, 0x08]));
        assert_eq!(
            stack.take_events(),
            vec![StackEvent::HidInput {
                handle: HANDLE,
                report: vec![0x30, 0x00, 0x08]
            }]
        );
        stack.send_hid(HANDLE, &[0x11, 0x10]);
        let packets = stack.take_acl();
        assert_eq!(packets.len(), 1);
        assert_eq!(&packets[0][6..], &[0x61, 0x00, 0xa2, 0x11, 0x10]);

        let mut down = vec![hci::EV_DISCONNECTION_COMPLETE, 4, 0];
        down.extend_from_slice(&HANDLE.to_le_bytes());
        down.push(0x13);
        stack.feed_event(&down);
        assert_eq!(
            stack.take_events(),
            vec![StackEvent::RemoteDisconnected { handle: HANDLE }]
        );
    }

    #[test]
    fn sync_pairs_a_new_remote_with_the_adapter_address() {
        let mut stack = Stack::new(Vec::new());
        answer_all(&mut stack);
        stack.take_events();
        stack.sync();
        assert_eq!(answer_all(&mut stack), vec![hci::INQUIRY]);
        let mut found = vec![hci::EV_INQUIRY_RESULT, 15, 1];
        found.extend_from_slice(&REMOTE);
        found.extend_from_slice(&[0; 8]);
        stack.feed_event(&found);
        assert_eq!(answer_all(&mut stack), vec![hci::CREATE_CONNECTION]);
        let mut up = vec![hci::EV_CONNECTION_COMPLETE, 11, 0];
        up.extend_from_slice(&HANDLE.to_le_bytes());
        up.extend_from_slice(&REMOTE);
        up.extend_from_slice(&[1, 0]);
        stack.feed_event(&up);
        assert_eq!(answer_all(&mut stack), vec![hci::AUTHENTICATION_REQUESTED]);
        let mut key_request = vec![hci::EV_LINK_KEY_REQUEST, 6];
        key_request.extend_from_slice(&REMOTE);
        stack.feed_event(&key_request);
        assert_eq!(answer_all(&mut stack), vec![hci::LINK_KEY_NEGATIVE_REPLY]);
        let mut pin_request = vec![hci::EV_PIN_CODE_REQUEST, 6];
        pin_request.extend_from_slice(&REMOTE);
        stack.feed_event(&pin_request);
        let commands = stack.take_commands();
        assert_eq!(opcode(&commands[0]), hci::PIN_CODE_REPLY);
        // The PIN is the adapter's own address.
        assert_eq!(&commands[0][10..16], &HOST);
        stack.feed_event(&complete(hci::PIN_CODE_REPLY, &[0]));
        let mut notification = vec![hci::EV_LINK_KEY_NOTIFICATION, 23];
        notification.extend_from_slice(&REMOTE);
        notification.extend_from_slice(&[5; 16]);
        notification.push(0);
        stack.feed_event(&notification);
        assert_eq!(stack.take_events(), vec![StackEvent::KeysChanged]);
        assert_eq!(stack.keys(), &[(REMOTE, [5; 16])]);
        // Authenticated: the stack opens the control channel itself.
        let mut done = vec![hci::EV_AUTHENTICATION_COMPLETE, 3, 0];
        done.extend_from_slice(&HANDLE.to_le_bytes());
        stack.feed_event(&done);
        let sent = sent_signals(&mut stack);
        assert_eq!(sent[0].0, SIG_CONNECTION_REQUEST);
        assert_eq!(words(&sent[0].2)[0], PSM_CONTROL);
    }
}
