/*!
This example shows how to use the qemu connector to read physical_memory
from a target machine. It also evaluates the number of read cycles per second
and prints them to stdout.
*/
use std::time::Instant;

use log::info;

use memflow::prelude::v1::*;

fn main() {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let mut connector = memflow_qemu::create_connector(&Default::default())
        .expect("unable to initialize qemu connector");

    let metadata = connector.metadata();
    info!("Received metadata: {:?}", metadata);

    const READ_SIZE: u32 = 0x1000;
    const READ_LIMIT: u32 = 0x100 - 1;
    let mut buf = vec![0; READ_SIZE as usize];
    let baseaddr = Address::from(1 * READ_SIZE);
    {
        let mem = &mut buf [..8];
        connector
            .phys_view()
            .read_raw_into(Address::from(baseaddr), mem)
            .data()
            .expect("unable to read physical memory");
        info!("Received memory: {:?}", mem);
    }

    let mut start = Instant::now();
    let mut counter = 0u32;
    let mut addr = baseaddr;
    let mut page_bound = baseaddr + READ_LIMIT * READ_SIZE;
    loop {
        let res = connector
            .phys_view()
            .read_raw_into(addr, &mut buf)
            .data();
        if let Err(err) = res {
            err.log_warn(format_args!("unable to read physical memory at {addr}#{counter}"));
            if counter <= 1 || counter >= READ_LIMIT {
                panic!("unable to read physical memory");
            }
            page_bound = addr;
            addr = baseaddr;
            continue
        }
        addr += READ_SIZE as u32;
        if addr >= page_bound {
            addr = baseaddr;
        }

        counter = counter.wrapping_add(1);
        if (counter & 0x7f_ffff) == 0 {
            let elapsed = start.elapsed();
            let elapsed_s = elapsed.as_secs_f64();
            if elapsed_s > 0.001 {
                let elapsed_ms = elapsed_s * 1000.0;
                let counter = f64::from(counter);
                info!("{} MB/sec", counter * READ_SIZE as f64 / elapsed_s / 0x10_0000u32 as f64);
                info!("{} reads/sec", (f64::from(counter)) / elapsed_s);
                info!("{} ms/read", elapsed_ms / (f64::from(counter)));
                //start += start.elapsed() - elapsed;
            }
            if counter == 0 {
                start = Instant::now();
            }
        }
    }
}
