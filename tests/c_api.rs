#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn test_c_api() {
        // Cargo only places the cdylib at target/<profile>/ during `cargo build`,
        // so build it explicitly before the Python script tries to load it.
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut build = Command::new(cargo);
        build.args(["build", "--lib"]);
        #[cfg(not(debug_assertions))]
        build.arg("--release");
        let build_status = build.status().expect("Failed to run cargo build");
        assert!(build_status.success(), "cargo build of the library failed");

        let mut command = Command::new("python3");
        command.arg("tests/c_api.py");

        #[cfg(debug_assertions)]
        {
            println!("Calling python script in debug mode.");
        }

        #[cfg(not(debug_assertions))]
        {
            println!("Calling python script in release mode.");
            command.arg("--release");
        }

        let output = command
            .output()
            .expect("Failed to execute command. Is python3 installed?");

        println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
        println!("stderr: {}", String::from_utf8_lossy(&output.stderr));

        assert!(
            output.status.success(),
            "Python script did not finish successfully"
        );
    }
}
