//! The USB side of the passthrough (lot WIIMOTE, W4): the Bluetooth adapter given to the program
//! (the `WinUSB` driver on it), read and written with `nusb`. HCI commands go by control
//! transfer, events come on the interrupt endpoint, ACL data both ways on the bulk endpoints, as
//! the Bluetooth USB transport says. One thread runs the [`Stack`](super::Stack); two more wait
//! on the adapter's endpoints.

use super::link_keys::{Address, LinkKey};

/// A Bluetooth adapter the system lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterInfo {
    /// The USB vendor id.
    pub vendor: u16,
    /// The USB product id.
    pub product: u16,
    /// What the adapter calls itself, or its ids.
    pub name: String,
    /// The driver the system has on it, when it tells.
    pub driver: Option<String>,
}

impl AdapterInfo {
    /// Whether the program can open it: the `WinUSB` driver is on it.
    #[must_use]
    pub fn ready(&self) -> bool {
        self.driver
            .as_deref()
            .is_some_and(|driver| driver.eq_ignore_ascii_case("winusb"))
    }

    /// Whether it has the `libusbK` driver Dolphin's guide puts on it: given to programs, but
    /// not one this program can open.
    #[must_use]
    pub fn for_dolphin_only(&self) -> bool {
        self.driver
            .as_deref()
            .is_some_and(|driver| driver.eq_ignore_ascii_case("libusbk"))
    }

    /// The adapter's ids as the settings keep them, `vvvv:pppp`.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor, self.product)
    }
}

/// What the program asks of the adapter's thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// The SYNC button: pair the remotes whose own SYNC button is pressed.
    Sync,
    /// An output report (report id first) for the remote of `handle`.
    Hid {
        /// The connection of the remote.
        handle: u16,
        /// The report, its id first.
        report: Vec<u8>,
    },
}

/// What the adapter's thread tells the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterEvent {
    /// The adapter is up; its address.
    Ready(Address),
    /// A remote can be driven.
    Connected {
        /// The connection of the remote.
        handle: u16,
        /// The remote's Bluetooth address.
        address: Address,
    },
    /// A remote went away.
    Disconnected {
        /// The connection it had.
        handle: u16,
    },
    /// An input report of a remote, report id first.
    Input {
        /// The connection of the remote.
        handle: u16,
        /// The report, its id first.
        report: Vec<u8>,
    },
    /// The pairings changed: all of them, to be saved.
    Keys(Vec<(Address, LinkKey)>),
    /// The adapter stopped answering; why.
    Failed(String),
}

#[cfg(windows)]
pub use imp::{list, Adapter};

#[cfg(not(windows))]
pub use stub::{list, Adapter};

#[cfg(not(windows))]
mod stub {
    use super::{AdapterEvent, AdapterInfo, Address, Ask, LinkKey};

    /// No adapter outside Windows yet.
    #[must_use]
    pub const fn list() -> Vec<AdapterInfo> {
        Vec::new()
    }

    /// An adapter never opened.
    #[derive(Debug)]
    pub struct Adapter;

    impl Adapter {
        /// Never opens.
        ///
        /// # Errors
        /// Always: the passthrough is not there on this system.
        pub fn open(_info: &AdapterInfo, _keys: Vec<(Address, LinkKey)>) -> Result<Self, String> {
            Err("the Bluetooth passthrough is not available on this system".to_owned())
        }

        /// Nothing asked.
        pub fn ask(&self, _ask: Ask) {}

        /// Nothing happened.
        #[must_use]
        pub const fn events(&self) -> Vec<AdapterEvent> {
            Vec::new()
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
    use std::sync::Arc;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use nusb::transfer::{
        Buffer, Bulk, BulkOrInterrupt, ControlOut, ControlType, In, Interrupt, Out, Recipient,
    };
    use nusb::{Endpoint, Interface, MaybeFuture};

    use super::super::stack::{Stack, StackEvent};
    use super::super::WII_MODULE;
    use super::{AdapterEvent, AdapterInfo, Address, Ask, LinkKey};

    /// The class, subclass and protocol of a Bluetooth adapter (wireless controller, radio
    /// frequency, Bluetooth programming interface).
    const BLUETOOTH: (u8, u8, u8) = (0xe0, 0x01, 0x01);
    /// The interrupt endpoint of the HCI events.
    const EVENTS_IN: u8 = 0x81;
    /// The bulk endpoints of the ACL data.
    const ACL_IN: u8 = 0x82;
    const ACL_OUT: u8 = 0x02;
    /// The longest HCI event (two bytes of header, 255 of parameters) and ACL packet read.
    const EVENT_BYTES: usize = 260;
    const ACL_BYTES: usize = 1028;
    /// How long a transfer out may take.
    const SEND: Duration = Duration::from_millis(500);
    /// How often the threads look at whether they should stop.
    const LOOK: Duration = Duration::from_millis(100);

    fn is_bluetooth(device: &nusb::DeviceInfo) -> bool {
        (device.vendor_id(), device.product_id()) == WII_MODULE
            || (device.class(), device.subclass(), device.protocol()) == BLUETOOTH
            || device.interfaces().any(|interface| {
                (
                    interface.class(),
                    interface.subclass(),
                    interface.protocol(),
                ) == BLUETOOTH
            })
    }

    fn info_of(device: &nusb::DeviceInfo) -> AdapterInfo {
        let (vendor, product) = (device.vendor_id(), device.product_id());
        AdapterInfo {
            vendor,
            product,
            name: device
                .product_string()
                .map_or_else(|| format!("{vendor:04x}:{product:04x}"), str::to_owned),
            driver: device.driver().map(str::to_owned),
        }
    }

    /// The Bluetooth adapters plugged in, whatever driver they have: the ones the system's
    /// device list has (an adapter Windows could not start is there too), then any other the
    /// USB library sees.
    #[must_use]
    pub fn list() -> Vec<AdapterInfo> {
        let mut adapters: Vec<AdapterInfo> = super::super::driver::present()
            .into_iter()
            .map(|present| AdapterInfo {
                vendor: present.vendor,
                product: present.product,
                name: present.name,
                driver: present.driver,
            })
            .collect();
        for adapter in seen_by_the_library() {
            if !adapters.iter().any(|known| known.key() == adapter.key()) {
                adapters.push(adapter);
            }
        }
        adapters
    }

    fn seen_by_the_library() -> Vec<AdapterInfo> {
        nusb::list_devices().wait().map_or_else(
            |_| Vec::new(),
            |devices| {
                devices
                    .filter(is_bluetooth)
                    .map(|device| info_of(&device))
                    .collect()
            },
        )
    }

    /// What wakes the stack's thread.
    enum Wake {
        Event(Vec<u8>),
        Acl(Vec<u8>),
        Ask(Ask),
        Broken(String),
    }

    /// An adapter open: its threads run until it is dropped.
    pub struct Adapter {
        wake: Sender<Wake>,
        events: Receiver<AdapterEvent>,
        stop: Arc<AtomicBool>,
        threads: Vec<JoinHandle<()>>,
    }

    impl std::fmt::Debug for Adapter {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter
                .debug_struct("Adapter")
                .field("threads", &self.threads.len())
                .finish_non_exhaustive()
        }
    }

    type Task = Box<dyn FnOnce() + Send>;

    fn spawn(name: &str, task: Task) -> Result<JoinHandle<()>, String> {
        std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(task)
            .map_err(|error| error.to_string())
    }

    impl Adapter {
        /// Opens the adapter `info` names and brings its stack up with the pairings `keys`.
        ///
        /// # Errors
        /// The adapter is not there, has another driver than `WinUSB`, or is held by another
        /// program (Dolphin).
        pub fn open(info: &AdapterInfo, keys: Vec<(Address, LinkKey)>) -> Result<Self, String> {
            let found = nusb::list_devices()
                .wait()
                .map_err(|error| error.to_string())?
                .find(|device| {
                    is_bluetooth(device)
                        && device.vendor_id() == info.vendor
                        && device.product_id() == info.product
                })
                .ok_or_else(|| "the adapter is not plugged in".to_owned())?;
            let device = found.open().wait().map_err(|error| error.to_string())?;
            let interface = device
                .claim_interface(0)
                .wait()
                .map_err(|error| error.to_string())?;
            let events_in = interface
                .endpoint::<Interrupt, In>(EVENTS_IN)
                .map_err(|error| error.to_string())?;
            let acl_in = interface
                .endpoint::<Bulk, In>(ACL_IN)
                .map_err(|error| error.to_string())?;
            let acl_out = interface
                .endpoint::<Bulk, Out>(ACL_OUT)
                .map_err(|error| error.to_string())?;

            let stop = Arc::new(AtomicBool::new(false));
            let (wake, woken) = channel();
            let (tell, events) = channel();
            let mut adapter = Self {
                wake,
                events,
                stop,
                threads: Vec::new(),
            };
            // A thread that cannot start drops the adapter, which stops the ones started.
            let (wake, stop) = (adapter.wake.clone(), adapter.stop.clone());
            adapter.threads.push(spawn(
                "wiimote-hci-events",
                Box::new(move || read(events_in, EVENT_BYTES, Wake::Event, &wake, &stop)),
            )?);
            let (wake, stop) = (adapter.wake.clone(), adapter.stop.clone());
            adapter.threads.push(spawn(
                "wiimote-hci-acl",
                Box::new(move || read(acl_in, ACL_BYTES, Wake::Acl, &wake, &stop)),
            )?);
            let stop = adapter.stop.clone();
            adapter.threads.push(spawn(
                "wiimote-hci-stack",
                Box::new(move || run(&interface, acl_out, keys, &woken, &tell, &stop)),
            )?);
            Ok(adapter)
        }

        /// Asks the adapter's thread for `ask`.
        pub fn ask(&self, ask: Ask) {
            // A thread that ended said so with `Failed`: nothing more to do here.
            let _ = self.wake.send(Wake::Ask(ask));
        }

        /// What happened since the last call.
        #[must_use]
        pub fn events(&self) -> Vec<AdapterEvent> {
            self.events.try_iter().collect()
        }
    }

    impl Drop for Adapter {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            for thread in self.threads.drain(..) {
                let _ = thread.join();
            }
        }
    }

    /// Reads `endpoint` until told to stop: each packet goes to the stack's thread.
    fn read<Kind: BulkOrInterrupt>(
        mut endpoint: Endpoint<Kind, In>,
        bytes: usize,
        wrap: fn(Vec<u8>) -> Wake,
        wake: &Sender<Wake>,
        stop: &AtomicBool,
    ) {
        // A read asks for whole packets of the endpoint.
        let packet = endpoint.max_packet_size().max(1);
        let size = bytes.div_ceil(packet) * packet;
        for _ in 0..2 {
            endpoint.submit(Buffer::new(size));
        }
        let mut errors = 0u32;
        while !stop.load(Ordering::SeqCst) {
            let Some(done) = endpoint.wait_next_complete(LOOK) else {
                continue;
            };
            match done.status {
                Ok(()) => {
                    errors = 0;
                    if let Some(data) = done.buffer.get(..done.actual_len) {
                        if !data.is_empty() && wake.send(wrap(data.to_vec())).is_err() {
                            break;
                        }
                    }
                }
                Err(error) => {
                    errors += 1;
                    if errors > 20 {
                        let _ = wake.send(Wake::Broken(error.to_string()));
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            let mut buffer = done.buffer;
            buffer.clear();
            buffer.set_requested_len(size);
            endpoint.submit(buffer);
        }
        endpoint.cancel_all();
        while endpoint.pending() > 0 {
            if endpoint.wait_next_complete(SEND).is_none() {
                break;
            }
        }
    }

    /// What goes to the adapter and comes from it, written to the file the environment variable
    /// `ZAXNES_WIIMOTE_TRACE` names, for a bring-up on real hardware. It holds the link keys: a
    /// file for the player's own eyes.
    struct Trace {
        file: Option<std::fs::File>,
        start: std::time::Instant,
    }

    impl Trace {
        fn open() -> Self {
            Self {
                file: std::env::var_os("ZAXNES_WIIMOTE_TRACE")
                    .and_then(|path| std::fs::File::create(path).ok()),
                start: std::time::Instant::now(),
            }
        }

        fn line(&mut self, what: &str, bytes: &[u8]) {
            use std::io::Write;
            let Some(file) = &mut self.file else {
                return;
            };
            let hex: Vec<String> = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            let millis = self.start.elapsed().as_millis();
            let _ = writeln!(file, "{millis:>8} {what} {}", hex.join(" "));
        }
    }

    /// Sends what the stack has ready; the error of the first transfer that fails.
    fn send(
        stack: &mut Stack,
        trace: &mut Trace,
        interface: &Interface,
        acl_out: &mut Endpoint<Bulk, Out>,
    ) -> Result<(), String> {
        for command in stack.take_commands() {
            trace.line("cmd >", &command);
            interface
                .control_out(
                    ControlOut {
                        control_type: ControlType::Class,
                        recipient: Recipient::Device,
                        request: 0,
                        value: 0,
                        index: 0,
                        data: &command,
                    },
                    SEND,
                )
                .wait()
                .map_err(|error| error.to_string())?;
        }
        for packet in stack.take_acl() {
            trace.line("acl >", &packet);
            acl_out
                .transfer_blocking(Buffer::from(packet), SEND)
                .status
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    fn told(stack: &Stack, event: StackEvent) -> AdapterEvent {
        match event {
            StackEvent::Ready(address) => AdapterEvent::Ready(address),
            StackEvent::RemoteConnected { handle, address } => {
                AdapterEvent::Connected { handle, address }
            }
            StackEvent::RemoteDisconnected { handle } => AdapterEvent::Disconnected { handle },
            StackEvent::HidInput { handle, report } => AdapterEvent::Input { handle, report },
            StackEvent::KeysChanged => AdapterEvent::Keys(stack.keys().to_vec()),
        }
    }

    /// The stack's thread: what the adapter says goes in, what the stack answers goes out.
    fn run(
        interface: &Interface,
        mut acl_out: Endpoint<Bulk, Out>,
        keys: Vec<(Address, LinkKey)>,
        woken: &Receiver<Wake>,
        tell: &Sender<AdapterEvent>,
        stop: &AtomicBool,
    ) {
        let mut stack = Stack::new(keys);
        let mut trace = Trace::open();
        let broken = loop {
            if let Err(why) = send(&mut stack, &mut trace, interface, &mut acl_out) {
                break Some(why);
            }
            let events = stack.take_events();
            if events
                .into_iter()
                .any(|event| tell.send(told(&stack, event)).is_err())
                || stop.load(Ordering::SeqCst)
            {
                break None;
            }
            match woken.recv_timeout(LOOK) {
                Ok(Wake::Event(packet)) => {
                    trace.line("evt <", &packet);
                    stack.feed_event(&packet);
                }
                Ok(Wake::Acl(packet)) => {
                    trace.line("acl <", &packet);
                    stack.feed_acl(&packet);
                }
                Ok(Wake::Ask(Ask::Sync)) => stack.sync(),
                Ok(Wake::Ask(Ask::Hid { handle, report })) => stack.send_hid(handle, &report),
                Ok(Wake::Broken(why)) => break Some(why),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break None,
            }
        };
        if let Some(why) = broken {
            let _ = tell.send(AdapterEvent::Failed(why));
        } else {
            // The adapter is let go: its remotes are switched off rather than left to find
            // out by themselves that nothing answers.
            stack.turn_off_all();
            let _ = send(&mut stack, &mut trace, interface, &mut acl_out);
        }
    }
}
