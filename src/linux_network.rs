use std::{fs, io, path::Path};

use crate::rates::Counters;

pub fn read_counters() -> io::Result<Counters> {
    read_interfaces(Path::new("/sys/class/net"))
}

fn read_interfaces(root: &Path) -> io::Result<Counters> {
    let mut counters = Counters::new();
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        match read_interface(&path) {
            Ok(Some((id, bytes))) => {
                counters.insert(id, bytes);
            }
            Ok(None) => {}
            // An adapter can disappear between listing and reading its files.
            Err(error) if error.kind() == io::ErrorKind::NotFound && !path.try_exists()? => {}
            Err(error) => return Err(error),
        }
    }
    Ok(counters)
}

fn read_interface(path: &Path) -> io::Result<Option<(u64, (u64, u64))>> {
    // Ethernet and Wi-Fi use ARPHRD_ETHER. A device link excludes software
    // bridges, veth, and VPN adapters that can duplicate physical traffic.
    if !path.join("device").try_exists()?
        || fs::read_to_string(path.join("type"))?.trim() != "1"
        || fs::read_to_string(path.join("operstate"))?.trim() != "up"
    {
        return Ok(None);
    }
    let number = |name| {
        fs::read_to_string(path.join(name))?
            .trim()
            .parse::<u64>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    };
    Ok(Some((
        number("ifindex")?,
        (
            number("statistics/rx_bytes")?,
            number("statistics/tx_bytes")?,
        ),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_virtual_and_down_interfaces_and_preserves_read_errors() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("stillane-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        struct Fixture(std::path::PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let fixture = Fixture(root);
        let ethernet = fixture.0.join("eth0");
        fs::create_dir_all(ethernet.join("device"))?;
        fs::create_dir_all(ethernet.join("statistics"))?;
        fs::write(ethernet.join("type"), "1\n")?;
        fs::write(ethernet.join("operstate"), "up\n")?;
        fs::write(ethernet.join("ifindex"), "7\n")?;
        fs::write(ethernet.join("statistics/rx_bytes"), "4294967300\n")?;
        fs::write(ethernet.join("statistics/tx_bytes"), "241\n")?;
        fs::create_dir(fixture.0.join("tun0"))?;
        fs::create_dir_all(fixture.0.join("eth1/device"))?;
        fs::write(fixture.0.join("eth1/type"), "1\n")?;
        fs::write(fixture.0.join("eth1/operstate"), "down\n")?;

        assert_eq!(
            read_interfaces(&fixture.0)?,
            [(7, (4294967300, 241))].into()
        );
        fs::write(ethernet.join("statistics/tx_bytes"), "invalid\n")?;
        assert_eq!(
            read_interfaces(&fixture.0).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        Ok(())
    }
}
