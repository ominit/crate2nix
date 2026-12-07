fn main() {
    println!(
        "main: debug_assertions={} panic={} rustflags={}; shared: {}; build script: {}",
        cfg!(debug_assertions),
        if cfg!(panic = "abort") { "abort" } else { "unwind" },
        cfg!(profile_rustflags),
        shared::describe(),
        include_str!(concat!(env!("OUT_DIR"), "/build_script.txt"))
    );
}

#[cfg(test)]
mod tests {
    // Tests unwind, whatever the profile's `panic` setting.
    #[test]
    #[should_panic]
    fn unwinds() {
        panic!("expected");
    }
}
