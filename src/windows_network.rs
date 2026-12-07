use std::{io, ptr, slice};

use windows_sys::Win32::NetworkManagement::{
    IpHelper::{
        FreeMibTable, GetIfTable2, IF_TYPE_ETHERNET_CSMACD, IF_TYPE_IEEE80211, MIB_IF_TABLE2,
    },
    Ndis::{IfOperStatusUp, MediaConnectStateDisconnected},
};

use crate::rates::Counters;

struct InterfaceTable(*mut MIB_IF_TABLE2);

impl Drop for InterfaceTable {
    fn drop(&mut self) {
        // The successful GetIfTable2 call owns this allocation.
        unsafe { FreeMibTable(self.0.cast()) };
    }
}

pub fn read_counters() -> io::Result<Counters> {
    const HARDWARE_INTERFACE: u8 = 1;
    let mut ptr = ptr::null_mut();
    // Windows fills the out pointer on success.
    let status = unsafe { GetIfTable2(&mut ptr) };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    if ptr.is_null() {
        return Err(io::Error::other("Windows returned no interface table"));
    }
    let table = InterfaceTable(ptr);

    // Windows allocates NumEntries contiguous records, including any ABI padding.
    let rows = unsafe {
        slice::from_raw_parts(
            ptr::addr_of!((*table.0).Table).cast(),
            (*table.0).NumEntries as usize,
        )
    };
    Ok(rows
        .iter()
        .filter(
            |row: &&windows_sys::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2| {
                matches!(row.Type, IF_TYPE_ETHERNET_CSMACD | IF_TYPE_IEEE80211)
                    && row.OperStatus == IfOperStatusUp
                    && row.MediaConnectState != MediaConnectStateDisconnected
                    && row.InterfaceAndOperStatusFlags._bitfield & HARDWARE_INTERFACE != 0
            },
        )
        .map(|row| {
            // Value is Windows' integer representation of the interface LUID.
            (
                unsafe { row.InterfaceLuid.Value },
                (row.InOctets, row.OutOctets),
            )
        })
        .collect())
}
