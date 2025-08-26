#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use beryllium::*;

const WINDOW_TITLE: &str = "Window on the 6 7";

fn main() {
    let sdl = Sdl::init(init::InitFlags::EVERYTHING);

    sdl.set_gl_context_major_version(3).unwrap();
    sdl.set_gl_context_major_version(3).unwrap();
    sdl.set_gl_profile(video::GlProfile::Core).unwrap();

    let win_args = video::CreateWinArgs {
        title: WINDOW_TITLE,
        width: 800,
        height: 600,
        allow_high_dpi: true,
        borderless: false,
        resizable: false,
    };

    let _win = sdl
        .create_gl_window(win_args)
        .expect("couldn't make window & context");

    'main_loop: loop {
        // Handle events this frame
        while let Some(event) = sdl.poll_events() {
            match event {
                (events::Event::Quit, _) => break 'main_loop,
                _ => (),
            }
        }

        // Events are now clear
        // Now capable of changing world state and draw
        unsafe {
          load_gl_with(|f_name| win.get_proc_address(f_name));

          glClearColor(0.2, 0.3, 0.3, 1.0);

          let mut vao = 0;
          glGenVertexArrays(1, &mut vao);
          assert_ne!(vao, 0);
        }
    }
}