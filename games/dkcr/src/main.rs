//! Donkey Kong Country Returns (SF8E01, revision 1) on the engine. Its addresses were found by
//! comparing its code with Super Mario Galaxy 2's (tools/find-like.py): its OS, KPAD and WPAD are
//! the same.

use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

// The two addresses of game.cfg: the hooks os_save_context and os_init_context.
sb4_host::os_hooks!(save_context: orig_fn_804b3190, init_context: orig_fn_804b3390);

// The Wii Remotes: Galaxy 2's KPAD (channels of 1672 bytes, records of 240).
sb4_host::pad_hooks!(probe: orig_fn_804cae80, get_info_async: orig_fn_804cb200, control_motor: orig_fn_804cb420);
sb4_host::speaker_hooks!(
    control: orig_fn_804cbc80,
    is_enabled: orig_fn_804cbc30,
    can_send: orig_fn_804cd450,
    send: orig_fn_804cd4e0,
    encode: orig_fn_805163c4,
);

// Its controller manager reads a remote only once it has been told of one, through the connect
// callback: on a Wii the system calls it when a remote comes (KPAD's sampling callback probes
// for one, which nothing runs here). Its update of every channel (80386f60, a virtual method
// called every frame) tells of them first, as Rayman Origins's does.
unsafe extern "Rust" {
    safe fn orig_fn_80386f60(c: &mut sb4_host::Cpu);
}

#[unsafe(no_mangle)]
pub fn hle_pad_update(c: &mut sb4_host::Cpu) {
    for chan in 0..4 {
        sb4_host::pad::announce_if_present(c, chan);
    }
    orig_fn_80386f60(c);
}

static PADS: sb4_host::pad::PadLibrary = sb4_host::pad::PadLibrary {
    kpad_channel0: 0x805c_bce8,
    kpad_channel_size: 1672,
    connect_callback: sb4_host::pad::Callback::Kpad(0x63C),
    repeat: 0x5EC,
    status_size: 0xF0,
    wpad_blocks: 0x805c_eed0,
    extension_callback: 0x8E4,
    motor_enabled: Some(0x8061_fa78),
    remote_idle: Some(0x8061_f9dc),
    nunchuk: true,
    speaker: Some(sb4_host::pad::Speaker { volume: 0x8061_fa77 }),
    wheel: false,
};

struct Game;

impl Port for Game {
    fn title(&self) -> &str {
        "Donkey Kong Country Returns"
    }

    fn code(&self) -> Code {
        Code {
            game_id: sb4_code::GAME_ID,
            entry_point: sb4_code::ENTRY_POINT,
            functions: &sb4_code::FUNCTIONS,
            code: &sb4_code::CODE,
            noreturn: &sb4_code::NORETURN,
            idle: &sb4_code::IDLE,
            modules: &sb4_code::MODULE_TEXT,
            pokes: &sb4_code::MODULE_POKES,
            intro: &sb4_code::INTRO,
        }
    }

    fn guest_os(&self) -> GuestOs {
        // __OSDispatchInterrupt and the decrementer's callback.
        GuestOs { dispatch_interrupt: 0x804b_7400, decrementer_callback: 0x804b_1c80 }
    }

    fn commit(&self) -> Option<&'static str> {
        None
    }

    fn loads_modules(&self) -> bool {
        true
    }

    fn pads(&self) -> Option<&'static sb4_host::pad::PadLibrary> {
        Some(&PADS)
    }
}

fn main() -> std::process::ExitCode {
    sb4_host::run(&Game)
}
