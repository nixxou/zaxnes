//! Pairing a Wii Remote with Windows' own Bluetooth from the program (lot WIIMOTE, owner request
//! of 2026-12-05): the remotes whose SYNC button is pressed are found, paired for good and given
//! their HID service, so that the Windows HID path ([`super::windows_hid`]) sees them. The PIN of
//! a SYNC pairing is the adapter's own address, lowest byte first: the remote then keeps the
//! adapter and comes back by itself when one of its buttons is pressed, and Windows keeps the
//! remote.
//!
//! The Win32 calls are `unsafe` by nature (an operating system interface): each one is wrapped
//! here with what makes it sound, and nothing else in the module is.

/// A Bluetooth address, most significant byte first (as it is written).
pub type Address = [u8; 6];

/// A Wii Remote Windows remembers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    /// Its address.
    pub address: Address,
    /// The name it gives (`Nintendo RVL-CNT-01`, `Nintendo RVL-CNT-01-TR`).
    pub name: String,
    /// Whether it is connected now.
    pub connected: bool,
}

/// How a remote found was linked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// Paired for good: it comes back by itself when one of its buttons is pressed.
    Kept,
    /// Connected without a pairing (the remote refused the PINs): it is found again by a search
    /// with its buttons 1 and 2 held.
    Passing,
}

/// What one look for remotes gave.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Round {
    /// The remotes linked.
    pub linked: Vec<(Address, How)>,
    /// A remote that answered but could not be linked; the system's error code.
    pub failed: Option<(Address, u32)>,
}

/// The address as it is written: `00:1F:32:AB:CD:EF`.
#[must_use]
pub fn display(address: Address) -> String {
    address
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// Whether `name` is a Wii Remote's (not a Balance Board's).
#[must_use]
pub fn is_remote_name(name: &str) -> bool {
    name.starts_with("Nintendo RVL-CNT-01")
}

/// Whether a device found is a Wii Remote: by its name, or, while the name is not known yet
/// (the first time a device answers), by its class of device.
#[must_use]
pub fn is_remote(name: &str, class: u32) -> bool {
    is_remote_name(name) || (name.is_empty() && matches!(class, 0x00_2504 | 0x00_0508))
}

/// The PIN of a SYNC pairing: the adapter's address, lowest byte first.
#[must_use]
pub const fn sync_pin(adapter: Address) -> [u8; 6] {
    [
        adapter[5], adapter[4], adapter[3], adapter[2], adapter[1], adapter[0],
    ]
}

#[cfg(windows)]
pub use imp::{forget, has_radio, remembered, round};

#[cfg(not(windows))]
pub use stub::{forget, has_radio, remembered, round};

#[cfg(not(windows))]
mod stub {
    use super::{Address, Known, Round};

    /// No system Bluetooth handled here outside Windows.
    #[must_use]
    pub const fn has_radio() -> bool {
        false
    }

    /// No remote remembered.
    #[must_use]
    pub const fn remembered() -> Vec<Known> {
        Vec::new()
    }

    /// Nothing to forget.
    #[must_use]
    pub const fn forget(_address: Address) -> bool {
        false
    }

    /// Nothing to look with.
    #[must_use]
    pub const fn round(_recent: &[Address]) -> Option<Round> {
        None
    }
}

#[cfg(windows)]
mod imp {
    use super::{is_remote, is_remote_name, sync_pin, Address, How, Known, Round};
    use windows_sys::core::{BOOL, GUID};
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothAuthenticateDevice, BluetoothAuthenticateDeviceEx, BluetoothFindDeviceClose,
        BluetoothFindFirstDevice, BluetoothFindFirstRadio, BluetoothFindNextDevice,
        BluetoothFindRadioClose, BluetoothGetRadioInfo, BluetoothRegisterForAuthenticationEx,
        BluetoothRemoveDevice, BluetoothSendAuthenticationResponseEx, BluetoothSetServiceState,
        BluetoothUnregisterAuthentication, MITMProtectionNotRequired, BLUETOOTH_ADDRESS,
        BLUETOOTH_ADDRESS_0, BLUETOOTH_AUTHENTICATE_RESPONSE,
        BLUETOOTH_AUTHENTICATION_CALLBACK_PARAMS, BLUETOOTH_DEVICE_INFO,
        BLUETOOTH_DEVICE_SEARCH_PARAMS, BLUETOOTH_FIND_RADIO_PARAMS, BLUETOOTH_RADIO_INFO,
        BLUETOOTH_SERVICE_ENABLE,
    };
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};

    /// The HID service of a Bluetooth device (`00001124-0000-1000-8000-00805F9B34FB`).
    static HID_SERVICE: GUID = GUID {
        data1: 0x0000_1124,
        data2: 0x0000,
        data3: 0x1000,
        data4: [0x80, 0x00, 0x00, 0x80, 0x5f, 0x9b, 0x34, 0xfb],
    };

    /// The system's `ERROR_BUSY`.
    const BUSY: u32 = 170;
    /// How many times a pairing the adapter is too busy for is asked.
    const BUSY_TRIES: u32 = 8;

    /// One inquiry lasts this many times 1.28 s.
    const INQUIRY_LENGTH: u8 = 3;

    /// Writes what the search sees to the file of `ZAXNES_WIIMOTE_TRACE`, when it is set.
    fn trace(line: &str) {
        use std::io::Write;
        let Some(path) = std::env::var_os("ZAXNES_WIIMOTE_TRACE") else {
            return;
        };
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "pair {line}");
        }
    }

    fn trace_device(what: &str, info: &BLUETOOTH_DEVICE_INFO) {
        trace(&format!(
            "{what} {} name={:?} class={:06x} connected={} remembered={} authenticated={}",
            super::display(written(info.Address)),
            name_of(info),
            info.ulClassofDevice,
            info.fConnected,
            info.fRemembered,
            info.fAuthenticated
        ));
    }

    fn size_of_u32<T>() -> u32 {
        u32::try_from(std::mem::size_of::<T>()).unwrap_or(u32::MAX)
    }

    /// Windows' first Bluetooth adapter, closed when dropped.
    struct Radio(HANDLE);

    impl Radio {
        fn first() -> Option<Self> {
            let params = BLUETOOTH_FIND_RADIO_PARAMS {
                dwSize: size_of_u32::<BLUETOOTH_FIND_RADIO_PARAMS>(),
            };
            let mut radio: HANDLE = std::ptr::null_mut();
            // SAFETY: `params` has its size set and `radio` is written by the call.
            let find = unsafe { BluetoothFindFirstRadio(&raw const params, &raw mut radio) };
            if find.is_null() {
                return None;
            }
            // SAFETY: `find` is the search handle just given.
            unsafe {
                BluetoothFindRadioClose(find);
            }
            Some(Self(radio))
        }

        /// The adapter's address, most significant byte first.
        fn address(&self) -> Option<Address> {
            // SAFETY: a plain data structure, valid when zeroed.
            let mut info: BLUETOOTH_RADIO_INFO = unsafe { std::mem::zeroed() };
            info.dwSize = size_of_u32::<BLUETOOTH_RADIO_INFO>();
            // SAFETY: `info` has its size set and is written by the call.
            if unsafe { BluetoothGetRadioInfo(self.0, &raw mut info) } != 0 {
                return None;
            }
            Some(written(info.address))
        }

        /// The devices the adapter knows, and with `inquiry` the ones it finds now as well (a
        /// search of a few seconds). Every kind is asked for, as the programs that are known to
        /// find Wii Remotes do: the ones wanted are sorted out afterwards.
        fn devices(&self, inquiry: bool) -> Vec<BLUETOOTH_DEVICE_INFO> {
            let params = BLUETOOTH_DEVICE_SEARCH_PARAMS {
                dwSize: size_of_u32::<BLUETOOTH_DEVICE_SEARCH_PARAMS>(),
                fReturnAuthenticated: 1,
                fReturnRemembered: 1,
                fReturnUnknown: 1,
                fReturnConnected: 1,
                fIssueInquiry: BOOL::from(inquiry),
                cTimeoutMultiplier: if inquiry { INQUIRY_LENGTH } else { 0 },
                hRadio: self.0,
            };
            // SAFETY: a plain data structure, valid when zeroed.
            let mut info: BLUETOOTH_DEVICE_INFO = unsafe { std::mem::zeroed() };
            info.dwSize = size_of_u32::<BLUETOOTH_DEVICE_INFO>();
            let mut found = Vec::new();
            // SAFETY: both structures have their size set; `info` is written by the call.
            let find = unsafe { BluetoothFindFirstDevice(&raw const params, &raw mut info) };
            if find.is_null() {
                return found;
            }
            loop {
                found.push(info);
                // SAFETY: `find` is the search handle; `info` keeps its size and is written.
                if unsafe { BluetoothFindNextDevice(find, &raw mut info) } == 0 {
                    break;
                }
            }
            // SAFETY: `find` is the search handle given above.
            unsafe {
                BluetoothFindDeviceClose(find);
            }
            found
        }
    }

    impl Drop for Radio {
        fn drop(&mut self) {
            // SAFETY: the handle was given by `BluetoothFindFirstRadio` and is closed once.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    /// The address as it is written, from the system's (lowest byte first).
    fn written(address: BLUETOOTH_ADDRESS) -> Address {
        // SAFETY: both fields of the union are plain bytes; the six bytes are always there.
        let bytes = unsafe { address.Anonymous.rgBytes };
        [
            bytes[5], bytes[4], bytes[3], bytes[2], bytes[1], bytes[0],
        ]
    }

    fn name_of(info: &BLUETOOTH_DEVICE_INFO) -> String {
        let length = info
            .szName
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(info.szName.len());
        String::from_utf16_lossy(&info.szName[..length])
    }

    /// Whether Windows has a Bluetooth adapter of its own.
    #[must_use]
    pub fn has_radio() -> bool {
        Radio::first().is_some()
    }

    /// The Wii Remotes Windows remembers.
    #[must_use]
    pub fn remembered() -> Vec<Known> {
        let Some(radio) = Radio::first() else {
            return Vec::new();
        };
        radio
            .devices(false)
            .iter()
            .map(|info| Known {
                address: written(info.Address),
                name: name_of(info),
                connected: info.fConnected != 0,
            })
            .filter(|known| is_remote_name(&known.name))
            .collect()
    }

    /// Makes Windows forget the remote; whether it did.
    #[must_use]
    pub fn forget(address: Address) -> bool {
        let address = BLUETOOTH_ADDRESS {
            Anonymous: BLUETOOTH_ADDRESS_0 {
                rgBytes: super::sync_pin(address),
            },
        };
        // SAFETY: `address` is a whole structure that outlives the call.
        unsafe { BluetoothRemoveDevice(&raw const address) == 0 }
    }

    /// Looks once (about 2.5 s) for Wii Remotes that can be found (SYNC pressed, or 1 and 2
    /// held) and links them; none without a Bluetooth adapter of Windows' own. A remote Windows
    /// remembers without a pairing and that is not connected is forgotten first, so that it is
    /// found anew, save the ones of `recent` (just linked: they may still be connecting). Takes
    /// seconds: to be called from a thread of its own.
    #[must_use]
    pub fn round(recent: &[Address]) -> Option<Round> {
        let radio = Radio::first()?;
        let adapter = radio.address()?;
        trace(&format!("round, adapter {}", super::display(adapter)));
        let mut round = Round::default();
        for mut info in radio.devices(true) {
            trace_device("seen", &info);
            let address = written(info.Address);
            if !is_remote(&name_of(&info), info.ulClassofDevice)
                || info.fConnected != 0
                || recent.contains(&address)
            {
                continue;
            }
            if info.fRemembered != 0 {
                if info.fAuthenticated == 0 {
                    // Remembered without a pairing and not connected: forgotten, to be found
                    // anew by the next look.
                    // SAFETY: the address is a whole structure that outlives the call.
                    let code = unsafe { BluetoothRemoveDevice(&raw const info.Address) };
                    trace(&format!("forgotten {code}"));
                }
                // Paired for good: it comes back by itself.
                continue;
            }
            let linked = link(&radio, &mut info, adapter, address);
            trace(&format!("link {linked:?}"));
            match linked {
                Ok(how) => round.linked.push((address, how)),
                Err(code) => round.failed = Some((address, code)),
            }
        }
        Some(round)
    }

    /// What the answer to the system's PIN request needs.
    struct Answer {
        radio: HANDLE,
        pin: [u8; 6],
    }

    /// The system asks for the PIN of the pairing in progress: the one of `context`.
    unsafe extern "system" fn give_pin(
        context: *const core::ffi::c_void,
        params: *const BLUETOOTH_AUTHENTICATION_CALLBACK_PARAMS,
    ) -> BOOL {
        // SAFETY: `context` is the `Answer` registered with the callback, alive until it is
        // unregistered; `params` is the system's, valid for the call. Null is refused.
        let (Some(answer), Some(params)) =
            (unsafe { context.cast::<Answer>().as_ref() }, unsafe {
                params.as_ref()
            })
        else {
            return 0;
        };
        // SAFETY: a plain data structure, valid when zeroed.
        let mut response: BLUETOOTH_AUTHENTICATE_RESPONSE = unsafe { std::mem::zeroed() };
        response.bthAddressRemote = params.deviceInfo.Address;
        response.authMethod = params.authenticationMethod;
        // SAFETY: the union was zeroed whole; its PIN field is plain bytes.
        unsafe {
            response.Anonymous.pinInfo.pin[..6].copy_from_slice(&answer.pin);
            response.Anonymous.pinInfo.pinLength = 6;
        }
        // SAFETY: the adapter's handle is open for the whole pairing; `response` is whole.
        unsafe {
            BluetoothSendAuthenticationResponseEx(answer.radio, &raw const response);
        }
        1
    }

    /// Links the remote `info`: paired with the PIN of the SYNC button (the adapter's address),
    /// else with the PIN of the buttons 1 and 2 (its own address), else not paired at all, then
    /// given its HID service. The system's error when the service cannot be given.
    fn link(
        radio: &Radio,
        info: &mut BLUETOOTH_DEVICE_INFO,
        adapter: Address,
        remote: Address,
    ) -> Result<How, u32> {
        let kept = [adapter, remote]
            .into_iter()
            .any(|address| {
                // The adapter may still be busy with the search that found the remote (seen on
                // the owner's adapter, error 170): the pairing is asked again a few times.
                let mut code = BUSY;
                for _ in 0..BUSY_TRIES {
                    code = authenticate(radio, info, sync_pin(address));
                    trace(&format!("authenticate {code}"));
                    if code != BUSY {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(400));
                }
                code == 0
            });
        // SAFETY: `info` is a whole structure and the service id a constant.
        let code = unsafe {
            BluetoothSetServiceState(
                radio.0,
                std::ptr::from_ref(info),
                &raw const HID_SERVICE,
                BLUETOOTH_SERVICE_ENABLE,
            )
        };
        match (code, kept) {
            (0, true) => Ok(How::Kept),
            (0, false) => Ok(How::Passing),
            (code, _) => Err(code),
        }
    }

    /// Pairs the remote with `pin`; 0, or the system's error.
    fn authenticate(radio: &Radio, info: &mut BLUETOOTH_DEVICE_INFO, pin: [u8; 6]) -> u32 {
        let code = authenticate_with_answer(radio, info, pin);
        if code == 0 || pin.contains(&0) {
            return code;
        }
        // The older call, which takes the PIN as text: it cannot carry a zero byte.
        let text = pin.map(u16::from);
        // SAFETY: `info` is a whole structure; `text` holds the six units announced.
        unsafe {
            BluetoothAuthenticateDevice(
                std::ptr::null_mut(),
                radio.0,
                std::ptr::from_mut(info),
                text.as_ptr(),
                6,
            )
        }
    }

    /// Pairs with the PIN given through the system's request for it.
    fn authenticate_with_answer(
        radio: &Radio,
        info: &mut BLUETOOTH_DEVICE_INFO,
        pin: [u8; 6],
    ) -> u32 {
        let answer = Answer {
            radio: radio.0,
            pin,
        };
        let mut registration = 0isize;
        // SAFETY: `info` is whole; `answer` outlives the registration, which is undone below
        // before it goes; the callback matches the signature the system calls.
        let registered = unsafe {
            BluetoothRegisterForAuthenticationEx(
                std::ptr::from_ref(info),
                &raw mut registration,
                Some(give_pin),
                std::ptr::from_ref(&answer).cast(),
            )
        };
        if registered != 0 {
            return registered;
        }
        // SAFETY: `info` is whole and written by the call; no window, no out-of-band data.
        let code = unsafe {
            BluetoothAuthenticateDeviceEx(
                std::ptr::null_mut(),
                radio.0,
                std::ptr::from_mut(info),
                std::ptr::null(),
                MITMProtectionNotRequired,
            )
        };
        // SAFETY: the registration handle given above, undone once.
        unsafe {
            BluetoothUnregisterAuthentication(registration);
        }
        code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sync_pin_is_the_adapter_address_backwards() {
        let adapter = [0x00, 0x1f, 0x32, 0xab, 0xcd, 0xef];
        assert_eq!([0xef, 0xcd, 0xab, 0x32, 0x1f, 0x00], sync_pin(adapter));
        assert_eq!("00:1F:32:AB:CD:EF", display(adapter));
    }

    #[test]
    fn only_the_remotes_are_paired() {
        assert!(is_remote_name("Nintendo RVL-CNT-01"));
        assert!(is_remote_name("Nintendo RVL-CNT-01-TR"));
        assert!(!is_remote_name("Nintendo RVL-WBC-01"));
        assert!(!is_remote_name("Keyboard"));
        assert!(is_remote("", 0x00_2504));
        assert!(!is_remote("Keyboard", 0x00_2504));
        assert!(!is_remote("", 0x00_2540));
    }
}
