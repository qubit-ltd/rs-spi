// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Bounded subprocess isolation for tests that would otherwise hang on
//! deadlock.

use std::env;
use std::io::Read;
use std::process::Command;
use std::process::Stdio;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// Runs one exact test in a child, returning true only in that child's body.
#[must_use]
pub(crate) fn enter(module_path: &str, test_fn: &str) -> bool {
    let test_name = match module_path.split_once("::") {
        Some((_, rest)) => format!("{rest}::{test_fn}"),
        None => test_fn.to_owned(),
    };
    assert!(
        !test_fn.is_empty() && test_fn != "main" && !test_name.is_empty() && test_name != "main",
        "invalid subprocess test name: {test_name}"
    );
    if env::var("SPI_CONTRACT_CHILD").as_deref() == Ok(test_name.as_str()) {
        return true;
    }
    let mut child = Command::new(env::current_exe().expect("test executable must be available"))
        .args(["--exact", &test_name, "--nocapture", "--test-threads=1"])
        .env("SPI_CONTRACT_CHILD", &test_name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("isolated test must start");
    let mut stdout = child.stdout.take().expect("child stdout must be piped");
    let mut stderr = child.stderr.take().expect("child stderr must be piped");
    let stdout_reader = thread::spawn(move || {
        let mut output = Vec::new();
        stdout.read_to_end(&mut output).expect("child stdout must be readable");
        output
    });
    let stderr_reader = thread::spawn(move || {
        let mut output = Vec::new();
        stderr.read_to_end(&mut output).expect("child stderr must be readable");
        output
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = child.try_wait().expect("child status must be readable") {
            let stdout_bytes = stdout_reader.join().expect("stdout reader must finish");
            let stderr_bytes = stderr_reader.join().expect("stderr reader must finish");
            let stdout = String::from_utf8_lossy(&stdout_bytes);
            let stderr = String::from_utf8_lossy(&stderr_bytes);
            assert!(
                status.success() && stdout.contains("1 passed") && !stdout.contains("0 passed"),
                "isolated test did not execute successfully: {test_name}\nstatus: {status}\nstdout:\n{stdout}\nstderr:\n{stderr}"
            );
            return false;
        }
        if Instant::now() >= deadline {
            child.kill().expect("hung child must be terminated");
            child.wait().expect("terminated child must be reaped");
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            panic!("registry contract deadlocked: {test_name}");
        }
        thread::sleep(Duration::from_millis(10));
    }
}
