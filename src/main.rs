use std::{fs, thread, time::Duration};

fn main() -> std::io::Result<()> {
    let width = 128;
    let height = 128;

    let mut t = 0.0;

    loop {
        let mut output = format!("P2\n{} {}\n255\n", width, height);
        for y in 0..height {
            for x in 0..width {
                let value = (((x + y) as f64 * 0.15 - t).sin() + 1.0) / 2.0 * 255.0;

                output.push_str(&format!("{:.0} ", value));
            }

            output.push('\n');
        }

        fs::write("img/diagonal-wave.pgm", output)?;

        t += 0.15;

        thread::sleep(Duration::from_millis(50));
    }
}
