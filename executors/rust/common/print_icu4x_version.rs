pub fn print(package: &cargo_metadata::Package) {
    // A git dependency is an unreleased ICU4X. Its commit goes into the
    // version, so that its results are not mixed up with those of the release
    // with the same version number.
    let commit = package
        .source
        .as_ref()
        .map(|source| source.repr.as_str())
        .filter(|repr| repr.starts_with("git+"))
        .and_then(|repr| repr.rsplit_once('#'))
        .map(|(_, commit)| commit);
    match commit {
        Some(commit) => println!(
            "cargo:rustc-env=CONFORMANCE_ICU4X_VERSION={}+{:.10}",
            package.version, commit
        ),
        None => println!(
            "cargo:rustc-env=CONFORMANCE_ICU4X_VERSION={}",
            package.version
        ),
    }
    println!("cargo:rustc-check-cfg=cfg(ver, values(\"1.3\", \"1.4\", \"1.5\", \"2.0-beta1\", \"2.0-beta2\", \"2.0\", \"2.1\", \"2.2\", \"2.3\", \"2.4\", \"main\"))");
    if commit.is_some() {
        // The unreleased ICU4X can differ from the release with the same
        // version number, so it gets its own value.
        println!("cargo:rustc-cfg=ver=\"main\"");
    } else if !package.version.pre.is_empty() {
        println!(
            "cargo:rustc-cfg=ver=\"{}.{}-{}\"",
            package.version.major, package.version.minor, package.version.pre,
        );
    } else {
        println!(
            "cargo:rustc-cfg=ver=\"{}.{}\"",
            package.version.major, package.version.minor,
        );
    }
}
