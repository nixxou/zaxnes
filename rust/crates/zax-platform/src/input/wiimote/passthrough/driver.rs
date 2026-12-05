//! The `WinUSB` driver of the passthrough's adapter, put on and taken off by the program itself
//! (lot WIIMOTE, W4) so that no third-party tool is needed. Putting it on gives the adapter the
//! `winusb.inf` Windows ships and signs (`%WINDIR%\INF\winusb.inf`), as "Update driver, Let me
//! pick, `WinUsb` Device" does in the Device Manager: nothing is signed and no certificate is
//! added. Taking it off removes the device and lets Windows find it again, with its own
//! Bluetooth driver. Both need administrator rights: the program starts itself again elevated
//! ([`run_elevated`]) and that second process does the work ([`install`], [`restore`]).
//!
//! The same way as the owner's `x360wheel-ffb` (`src/winusb.rs`), which this follows.
//!
//! The Win32 calls are `unsafe` by nature (an operating system interface): each one is wrapped
//! here with what makes it sound, and nothing else in the module is.

#[cfg(windows)]
pub use imp::{install, present, restore, run_elevated};

#[cfg(not(windows))]
pub use stub::{install, present, restore, run_elevated};

/// The argument that makes the program do a driver action and leave: it is followed by `install`
/// or `restore`, the adapter's `vvvv:pppp` and the file the report goes to.
pub const ARGUMENT: &str = "--wiimote-adapter-driver";

/// A Bluetooth adapter the system has, whatever state it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Present {
    /// The USB vendor id.
    pub vendor: u16,
    /// The USB product id.
    pub product: u16,
    /// What the system calls it.
    pub name: String,
    /// The driver the system gave it.
    pub driver: Option<String>,
}

/// The ids of a hardware id such as `USB\VID_057E&PID_0305&REV_0100`.
#[must_use]
pub fn ids_of_hardware_id(id: &str) -> Option<(u16, u16)> {
    let id = id.to_ascii_uppercase();
    let after = |mark: &str| {
        let at = id.find(mark)? + mark.len();
        u16::from_str_radix(id.get(at..at + 4)?, 16).ok()
    };
    Some((after("VID_")?, after("PID_")?))
}

/// The ids of `vvvv:pppp`.
#[must_use]
pub fn parse_ids(text: &str) -> Option<(u16, u16)> {
    let (vendor, product) = text.split_once(':')?;
    Some((
        u16::from_str_radix(vendor, 16).ok()?,
        u16::from_str_radix(product, 16).ok()?,
    ))
}

/// What the elevated process does for the arguments after [`ARGUMENT`]: the report, written to
/// the file named last; the process's exit code.
#[must_use]
pub fn run_argument(arguments: &[&str]) -> i32 {
    let [action, ids, report] = arguments else {
        return 2;
    };
    let result = match (*action, parse_ids(ids)) {
        ("install", Some((vendor, product))) => install(vendor, product),
        ("restore", Some((vendor, product))) => restore(vendor, product),
        _ => Err("unknown driver action".to_owned()),
    };
    let (code, text) = match result {
        Ok(text) => (0, text),
        Err(text) => (1, text),
    };
    if std::fs::write(report, text).is_err() {
        return 3;
    }
    code
}

#[cfg(not(windows))]
mod stub {
    const NOT_HERE: &str = "the adapter's driver is only handled on Windows";

    /// No adapter is looked for.
    #[must_use]
    pub const fn present() -> Vec<super::Present> {
        Vec::new()
    }

    /// Nothing to install.
    ///
    /// # Errors
    /// Always.
    pub fn install(_vendor: u16, _product: u16) -> Result<String, String> {
        Err(NOT_HERE.to_owned())
    }

    /// Nothing to restore.
    ///
    /// # Errors
    /// Always.
    pub fn restore(_vendor: u16, _product: u16) -> Result<String, String> {
        Err(NOT_HERE.to_owned())
    }

    /// Nothing to run.
    ///
    /// # Errors
    /// Always.
    pub fn run_elevated(_action: &str, _vendor: u16, _product: u16) -> Result<String, String> {
        Err(NOT_HERE.to_owned())
    }
}

#[cfg(windows)]
mod imp {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use windows_sys::core::GUID;
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        DiInstallDevice, SetupDiBuildDriverInfoList, SetupDiCallClassInstaller,
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiEnumDriverInfoW,
        SetupDiGetClassDevsW, SetupDiGetDeviceInstallParamsW, SetupDiGetDeviceInstanceIdW,
        SetupDiGetDeviceRegistryPropertyW, SetupDiSetClassInstallParamsW,
        SetupDiSetDeviceInstallParamsW, SetupDiSetDeviceRegistryPropertyW,
        SetupDiSetSelectedDriverW, DICS_FLAG_GLOBAL, DICS_PROPCHANGE, DIF_PROPERTYCHANGE,
        DIGCF_ALLCLASSES, DIGCF_PRESENT, DIIDFLAG_NOFINISHINSTALLUI, DI_ENUMSINGLEINF,
        DI_FLAGSEX_ALLOWEXCLUDEDDRVS, HDEVINFO, SPDIT_CLASSDRIVER, SPDRP_CLASSGUID,
        SPDRP_COMPATIBLEIDS, SPDRP_DEVICEDESC, SPDRP_FRIENDLYNAME, SPDRP_HARDWAREID, SPDRP_SERVICE,
        SP_CLASSINSTALL_HEADER, SP_DEVINFO_DATA, SP_DEVINSTALL_PARAMS_W, SP_DRVINFO_DATA_V2_W,
        SP_PROPCHANGE_PARAMS,
    };

    /// The "USB devices" class of `winusb.inf`.
    const USB_DEVICE_CLASS: &str = "{88BAE032-5A81-49F0-BC3D-A4FF138216D6}";
    const USB_DEVICE_GUID: GUID = GUID {
        data1: 0x88BA_E032,
        data2: 0x5A81,
        data3: 0x49F0,
        data4: [0xBC, 0x3D, 0xA4, 0xFF, 0x13, 0x82, 0x16, 0xD6],
    };
    /// The device interface declared for the adapter (a GUID of Zaxnes's own).
    const DEVICE_INTERFACE: &str = "{6E3C1A52-9B7D-4F0E-A1C4-5D2B8F7E3A90}";
    /// `CREATE_NO_WINDOW`: the tools started show no console.
    const NO_WINDOW: u32 = 0x0800_0000;

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text)
            .encode_wide()
            .chain(Some(0))
            .collect()
    }

    fn from_wide(text: &[u16]) -> String {
        let end = text
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(text.len());
        String::from_utf16_lossy(&text[..end])
    }

    fn size_of_u32<T>() -> u32 {
        u32::try_from(std::mem::size_of::<T>()).unwrap_or(u32::MAX)
    }

    fn bytes_u32(units: &[u16]) -> u32 {
        u32::try_from(std::mem::size_of_val(units)).unwrap_or(u32::MAX)
    }

    fn last_error(what: &str) -> String {
        format!("{what}: {}", std::io::Error::last_os_error())
    }

    /// A `SetupAPI` device list, freed at the end.
    struct Devices(HDEVINFO);

    impl Drop for Devices {
        fn drop(&mut self) {
            // SAFETY: the list was made by SetupDiGetClassDevsW and is freed once.
            unsafe { SetupDiDestroyDeviceInfoList(self.0) };
        }
    }

    fn new_device() -> SP_DEVINFO_DATA {
        SP_DEVINFO_DATA {
            cbSize: size_of_u32::<SP_DEVINFO_DATA>(),
            ..Default::default()
        }
    }

    fn hardware_ids(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Vec<String> {
        texts(set, device, SPDRP_HARDWAREID)
    }

    /// A text property of the device, each of its strings.
    fn texts(set: HDEVINFO, device: &SP_DEVINFO_DATA, property: u32) -> Vec<String> {
        let mut text = vec![0u16; 1024];
        // SAFETY: the buffer is `text`, its size given in bytes; the other outputs are not asked.
        let got = unsafe {
            SetupDiGetDeviceRegistryPropertyW(
                set,
                device,
                property,
                std::ptr::null_mut(),
                text.as_mut_ptr().cast::<u8>(),
                bytes_u32(&text),
                std::ptr::null_mut(),
            )
        };
        if got == 0 {
            return Vec::new();
        }
        text.split(|unit| *unit == 0)
            .filter(|id| !id.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }

    /// The Bluetooth adapters among the USB devices present, whatever state they are in: one
    /// Windows' own Bluetooth could not start is listed too, so that it can be given `WinUSB`.
    #[must_use]
    pub fn present() -> Vec<super::Present> {
        let enumerator = wide("USB");
        // SAFETY: the enumerator is a nul-terminated string that outlives the call.
        let set = unsafe {
            SetupDiGetClassDevsW(
                std::ptr::null(),
                enumerator.as_ptr(),
                std::ptr::null_mut(),
                DIGCF_ALLCLASSES | DIGCF_PRESENT,
            )
        };
        if set == -1 {
            return Vec::new();
        }
        let set = Devices(set);
        let mut found = Vec::new();
        let mut device = new_device();
        let mut index = 0;
        // SAFETY: `device` is a SP_DEVINFO_DATA with its size set, written by the call.
        while unsafe { SetupDiEnumDeviceInfo(set.0, index, &raw mut device) } != 0 {
            index += 1;
            let ids = hardware_ids(set.0, &device);
            let Some((vendor, product)) = ids
                .iter()
                .filter(|id| !id.to_ascii_uppercase().contains("&MI_"))
                .find_map(|id| super::ids_of_hardware_id(id))
            else {
                continue;
            };
            let bluetooth = texts(set.0, &device, SPDRP_COMPATIBLEIDS)
                .iter()
                .any(|id| id.eq_ignore_ascii_case("USB\\Class_E0&SubClass_01&Prot_01"));
            if !bluetooth && (vendor, product) != super::super::WII_MODULE {
                continue;
            }
            let first = |property| texts(set.0, &device, property).into_iter().next();
            found.push(super::Present {
                vendor,
                product,
                name: first(SPDRP_FRIENDLYNAME)
                    .or_else(|| first(SPDRP_DEVICEDESC))
                    .unwrap_or_else(|| format!("{vendor:04x}:{product:04x}")),
                driver: first(SPDRP_SERVICE),
            });
        }
        found
    }

    /// The USB devices present and, among them, the adapter `vendor:product` (the whole device,
    /// not one of its interfaces).
    fn find(vendor: u16, product: u16) -> Result<(Devices, SP_DEVINFO_DATA, String), String> {
        let enumerator = wide("USB");
        // SAFETY: the enumerator is a nul-terminated string that outlives the call.
        let set = unsafe {
            SetupDiGetClassDevsW(
                std::ptr::null(),
                enumerator.as_ptr(),
                std::ptr::null_mut(),
                DIGCF_ALLCLASSES | DIGCF_PRESENT,
            )
        };
        if set == -1 {
            return Err(last_error("SetupDiGetClassDevs"));
        }
        let set = Devices(set);
        let wanted = format!("USB\\VID_{vendor:04X}&PID_{product:04X}");
        let mut device = new_device();
        let mut index = 0;
        // SAFETY: `device` is a SP_DEVINFO_DATA with its size set, written by the call.
        while unsafe { SetupDiEnumDeviceInfo(set.0, index, &raw mut device) } != 0 {
            let found = hardware_ids(set.0, &device).into_iter().find(|id| {
                let id = id.to_ascii_uppercase();
                id.starts_with(&wanted) && !id.contains("&MI_")
            });
            if let Some(id) = found {
                return Ok((set, device, id));
            }
            index += 1;
        }
        Err("the adapter is not plugged in".to_owned())
    }

    fn instance_id(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Result<String, String> {
        let mut text = vec![0u16; 512];
        let size = u32::try_from(text.len()).unwrap_or(u32::MAX);
        // SAFETY: the buffer is `text`, its size given in characters.
        let got = unsafe {
            SetupDiGetDeviceInstanceIdW(set, device, text.as_mut_ptr(), size, std::ptr::null_mut())
        };
        if got == 0 {
            return Err(last_error("SetupDiGetDeviceInstanceId"));
        }
        Ok(from_wide(&text))
    }

    /// Restarts the device so that the driver just chosen is the one loaded.
    fn restart(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> bool {
        let params = SP_PROPCHANGE_PARAMS {
            ClassInstallHeader: SP_CLASSINSTALL_HEADER {
                cbSize: size_of_u32::<SP_CLASSINSTALL_HEADER>(),
                InstallFunction: DIF_PROPERTYCHANGE,
            },
            StateChange: DICS_PROPCHANGE,
            Scope: DICS_FLAG_GLOBAL,
            HwProfile: 0,
        };
        // SAFETY: the header is the first field of `params`, whose whole size is given.
        unsafe {
            SetupDiSetClassInstallParamsW(
                set,
                device,
                &raw const params.ClassInstallHeader,
                size_of_u32::<SP_PROPCHANGE_PARAMS>(),
            ) != 0
                && SetupDiCallClassInstaller(DIF_PROPERTYCHANGE, set, device) != 0
        }
    }

    /// Puts `WinUSB` on the adapter `vendor:product`. Administrator rights needed.
    ///
    /// # Errors
    /// The adapter is not there, or Windows refused a step; which one and why.
    #[allow(clippy::too_many_lines)] // one run of SetupAPI calls, as the Device Manager does
    pub fn install(vendor: u16, product: u16) -> Result<String, String> {
        let inf = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_owned())
            + "\\INF\\winusb.inf";
        if !std::path::Path::new(&inf).exists() {
            return Err(format!("{inf} not found"));
        }
        let (set, mut device, id) = find(vendor, product)?;
        let mut log = vec![format!("adapter: {id}")];

        // The adapter goes to the class of winusb.inf, or Windows does not offer that driver.
        let class = device.ClassGuid;
        let same = class.data1 == USB_DEVICE_GUID.data1
            && class.data2 == USB_DEVICE_GUID.data2
            && class.data3 == USB_DEVICE_GUID.data3
            && class.data4 == USB_DEVICE_GUID.data4;
        if !same {
            let class = wide(USB_DEVICE_CLASS);
            // SAFETY: the property is the nul-terminated string `class`, its size in bytes.
            let set_class = unsafe {
                SetupDiSetDeviceRegistryPropertyW(
                    set.0,
                    &raw mut device,
                    SPDRP_CLASSGUID,
                    class.as_ptr().cast::<u8>(),
                    bytes_u32(&class),
                )
            };
            if set_class == 0 {
                return Err(last_error("SetupDiSetDeviceRegistryProperty"));
            }
            device.ClassGuid = USB_DEVICE_GUID;
        }

        // Only the drivers of Windows' own winusb.inf are listed.
        let mut params = SP_DEVINSTALL_PARAMS_W {
            cbSize: size_of_u32::<SP_DEVINSTALL_PARAMS_W>(),
            ..Default::default()
        };
        // SAFETY: `params` has its size set and is written by the call.
        if unsafe { SetupDiGetDeviceInstallParamsW(set.0, &raw const device, &raw mut params) } == 0
        {
            return Err(last_error("SetupDiGetDeviceInstallParams"));
        }
        let path = wide(&inf);
        let Some(room) = params.DriverPath.get_mut(..path.len()) else {
            return Err(format!("{inf}: path too long"));
        };
        room.copy_from_slice(&path);
        params.Flags |= DI_ENUMSINGLEINF;
        params.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS;
        // SAFETY: `params` is whole and only read by the call.
        if unsafe { SetupDiSetDeviceInstallParamsW(set.0, &raw const device, &raw const params) }
            == 0
        {
            return Err(last_error("SetupDiSetDeviceInstallParams"));
        }
        // SAFETY: `device` belongs to `set`.
        if unsafe { SetupDiBuildDriverInfoList(set.0, &raw mut device, SPDIT_CLASSDRIVER) } == 0 {
            return Err(last_error("SetupDiBuildDriverInfoList"));
        }
        let mut driver = SP_DRVINFO_DATA_V2_W {
            cbSize: size_of_u32::<SP_DRVINFO_DATA_V2_W>(),
            ..Default::default()
        };
        let mut chosen = None;
        let mut index = 0;
        // SAFETY: `driver` has its size set and is written by the call.
        while unsafe {
            SetupDiEnumDriverInfoW(
                set.0,
                &raw const device,
                SPDIT_CLASSDRIVER,
                index,
                &raw mut driver,
            )
        } != 0
        {
            let name = from_wide(&driver.Description);
            log.push(format!("driver offered: {name}"));
            if chosen.is_none() && name.to_ascii_lowercase().contains("winusb") {
                chosen = Some(driver);
            }
            index += 1;
        }
        let Some(mut driver) = chosen else {
            return Err(format!("WinUSB not offered by {inf}\n{}", log.join("\n")));
        };

        // SAFETY: `device` and `driver` come from `set`'s lists.
        if unsafe { SetupDiSetSelectedDriverW(set.0, &raw mut device, &raw mut driver) } == 0 {
            return Err(last_error("SetupDiSetSelectedDriver"));
        }
        let mut reboot = 0;
        // SAFETY: no parent window; `device` and `driver` come from `set`; `reboot` is written.
        let installed = unsafe {
            DiInstallDevice(
                std::ptr::null_mut(),
                set.0,
                &raw const device,
                &raw const driver,
                DIIDFLAG_NOFINISHINSTALLUI,
                &raw mut reboot,
            )
        };
        if installed == 0 {
            return Err(format!(
                "{}\n{}",
                last_error("DiInstallDevice"),
                log.join("\n")
            ));
        }
        // A device interface, as Zadig's own driver package declares one: libusb programs
        // (Dolphin) may look the adapter up by it. WinUSB reads it when the adapter starts.
        let declared = instance_id(set.0, &device).and_then(|id| {
            let key = format!("HKLM\\SYSTEM\\CurrentControlSet\\Enum\\{id}\\Device Parameters");
            run_tool(
                "reg.exe",
                &[
                    "add",
                    &key,
                    "/v",
                    "DeviceInterfaceGUIDs",
                    "/t",
                    "REG_MULTI_SZ",
                    "/d",
                    DEVICE_INTERFACE,
                    "/f",
                ],
            )
        });
        if let Err(error) = declared {
            log.push(format!("device interface not declared: {error}"));
        }
        // The Bluetooth driver stays loaded, and the interface unread, until the adapter restarts.
        if restart(set.0, &device) {
            reboot = 0;
        } else {
            reboot = 1;
        }
        log.push(
            if reboot == 0 {
                "WinUSB installed."
            } else {
                "WinUSB installed: unplug the adapter and plug it back in."
            }
            .to_owned(),
        );
        Ok(log.join("\n"))
    }

    fn run_tool(tool: &str, arguments: &[&str]) -> Result<String, String> {
        let output = Command::new(tool)
            .args(arguments)
            .creation_flags(NO_WINDOW)
            .output()
            .map_err(|error| format!("{tool}: {error}"))?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if output.status.success() {
            Ok(text)
        } else {
            Err(format!("{tool} {}: {text}", arguments.join(" ")))
        }
    }

    fn pnputil(arguments: &[&str]) -> Result<String, String> {
        run_tool("pnputil.exe", arguments)
    }

    /// Gives the adapter `vendor:product` back to Windows: the device is removed and found
    /// again, with the driver Windows picks for it (its Bluetooth one). Administrator rights
    /// needed.
    ///
    /// # Errors
    /// The adapter is not there, or `pnputil` refused; why.
    pub fn restore(vendor: u16, product: u16) -> Result<String, String> {
        let id = {
            let (set, device, _) = find(vendor, product)?;
            instance_id(set.0, &device)?
        };
        let removed = pnputil(&["/remove-device", &id])?;
        let scanned = pnputil(&["/scan-devices"])?;
        Ok(format!(
            "adapter: {id}\n{removed}\n{scanned}\nWindows driver restored."
        ))
    }

    /// Starts the program again as administrator to `install` or `restore` the driver of
    /// `vendor:product`, waits for it and returns its report. Windows asks the user first.
    ///
    /// # Errors
    /// The user refused, or the action failed; its report.
    pub fn run_elevated(action: &str, vendor: u16, product: u16) -> Result<String, String> {
        let program = std::env::current_exe().map_err(|error| error.to_string())?;
        let report =
            std::env::temp_dir().join(format!("zaxnes-adapter-driver-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&report);
        // PowerShell starts the elevated process and gives its exit code back; paths go in
        // single quotes, a quote in them doubled.
        let quoted = |text: &str| format!("'{}'", text.replace('\'', "''"));
        let script = format!(
            "$p = Start-Process -FilePath {} -ArgumentList {},{},{},{} -Verb RunAs -Wait \
             -PassThru -WindowStyle Hidden; exit $p.ExitCode",
            quoted(&program.to_string_lossy()),
            quoted(super::ARGUMENT),
            quoted(action),
            quoted(&format!("{vendor:04x}:{product:04x}")),
            quoted(&format!("\"{}\"", report.to_string_lossy())),
        );
        let status = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(NO_WINDOW)
            .status()
            .map_err(|error| format!("powershell: {error}"))?;
        let text = std::fs::read_to_string(&report).unwrap_or_default();
        let _ = std::fs::remove_file(&report);
        if status.success() {
            Ok(text)
        } else if text.is_empty() {
            Err("the administrator rights were refused, or the action did not start".to_owned())
        } else {
            Err(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ids_are_read_and_a_wrong_argument_is_refused() {
        assert_eq!(Some((0x057e, 0x0305)), parse_ids("057e:0305"));
        assert_eq!(None, parse_ids("057e"));
        assert_eq!(
            Some((0x057e, 0x0305)),
            ids_of_hardware_id("USB\\VID_057E&PID_0305&REV_0100")
        );
        assert_eq!(None, ids_of_hardware_id("USB\\ROOT_HUB30"));
        assert_eq!(None, parse_ids("zzzz:0305"));
        assert_eq!(2, run_argument(&["install"]));
        let report = std::env::temp_dir().join("zaxnes-adapter-driver-test.txt");
        let path = report.to_string_lossy().into_owned();
        assert_eq!(1, run_argument(&["paint", "057e:0305", &path]));
        assert_eq!(
            Some("unknown driver action".to_owned()),
            std::fs::read_to_string(&report).ok()
        );
        let _ = std::fs::remove_file(&report);
    }
}
