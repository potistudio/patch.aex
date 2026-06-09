use pipl::{PIPLType, Property};

fn main() {
	pipl::plugin_build(vec![
		Property::Kind(PIPLType::AEGP),
		Property::Name("patch"),
		Property::Category("General Plugin"),
		#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
		Property::CodeWin64X86("EntryPointFunc"),
		#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
		Property::CodeMacARM64("EntryPointFunc"),
		#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
		Property::CodeMacIntel64("EntryPointFunc"),
	]);
}
