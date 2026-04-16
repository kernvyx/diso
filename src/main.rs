#![no_std]
#![no_main]

use log::info;
use uefi::{
    Result,
    prelude::*,
    proto::console::gop::{BltOp, BltPixel, GraphicsOutput},
};

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    if let Err(e) = draw_bg() {
        info!("Failed to draw background: {:?}", e);
        return e.status();
    }

    loop {}
}

fn draw_bg() -> Result {
    let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)?;

    let (width, height) = gop.current_mode_info().resolution();

    gop.blt(BltOp::VideoFill {
        color: BltPixel::new(51, 51, 255),
        dest: (0, 0),
        dims: (width, height),
    })?;

    Ok(())
}
