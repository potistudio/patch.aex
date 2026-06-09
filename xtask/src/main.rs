use std::{
	env, fs,
	path::PathBuf,
	process::{Command, exit},
};

fn main() {
	let mut args = env::args().skip(1);
	let task = args.next().unwrap_or_else(|| "bundle".to_string());
	let release = args.any(|a| a == "--release");

	match task.as_str() {
		"bundle" => bundle(release),
		other => {
			eprintln!("Unknown task: {other}");
			eprintln!("Usage: cargo xtask bundle [--release]");
			exit(1);
		}
	}
}

fn bundle(release: bool) {
	let root = project_root();
	let profile = if release { "release" } else { "debug" };

	let mut cmd = Command::new("cargo");
	cmd.args(["build"]).current_dir(&root);
	if release {
		cmd.arg("--release");
	}
	let status = cmd.status().expect("failed to spawn cargo");
	if !status.success() {
		exit(status.code().unwrap_or(1));
	}

	let target = root.join("target").join(profile);
	let dylib = target.join("libplugin.dylib");
	let rsrc = target.join("plugin.rsrc");

	for p in [&dylib, &rsrc] {
		if !p.exists() {
			eprintln!("Not found: {}", p.display());
			exit(1);
		}
	}

	// DoCenter.plugin/Contents/{MacOS,Resources}/
	let bundle_dir = root.join("dist").join("patch.plugin");
	let contents = bundle_dir.join("Contents");
	let macos_dir = contents.join("MacOS");
	let res_dir = contents.join("Resources");

	if bundle_dir.exists() {
		fs::remove_dir_all(&bundle_dir).unwrap();
	}
	fs::create_dir_all(&macos_dir).unwrap();
	fs::create_dir_all(&res_dir).unwrap();

	fs::copy(&dylib, macos_dir.join("patch")).unwrap();
	fs::copy(&rsrc, res_dir.join("patch.rsrc")).unwrap();
	fs::write(contents.join("Info.plist"), INFO_PLIST).unwrap();

	println!("Bundle ready: {}", bundle_dir.display());
}

fn project_root() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.unwrap()
		.to_path_buf()
}

const INFO_PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key>
	<string>patch</string>
	<key>CFBundleIdentifier</key>
	<string>com.potistudio.patch</string>
	<key>CFBundleName</key>
	<string>patch</string>
	<key>CFBundlePackageType</key>
	<string>BNDL</string>
	<key>CFBundleShortVersionString</key>
	<string>0.0.1</string>
	<key>CFBundleVersion</key>
	<string>1</string>
	<key>CFBundleSignature</key>
	<string>8BIM</string>
</dict>
</plist>
"#;
