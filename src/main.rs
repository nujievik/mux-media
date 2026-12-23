use mux_media::{MuxLogger, run};

fn main() -> Result<(), i32> {
    let res = run().or_else(|e| {
        if e.use_stderr() {
            e.print();
            MuxLogger::print_try_help();
            Err(e.code())
        } else {
            Ok(())
        }
    });
    pause_before_exit();
    res
}

fn pause_before_exit() {
    #[cfg(windows)]
    {
        use std::io::{self, IsTerminal, Write};
        use winapi::um::wincon::GetConsoleProcessList;

        let is_alone = || unsafe {
            let mut buffer = [0u32; 2];
            GetConsoleProcessList(buffer.as_mut_ptr(), 2) == 1
        };

        if io::stdin().is_terminal() && io::stdout().is_terminal() && is_alone() {
            print!("\n{}...", mux_media::Msg::PressEnterToExit);
            let _ = io::stdout().flush();
            let _ = io::stdin().read_line(&mut String::new());
        }
    }
}
