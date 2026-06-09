use after_effects::{
	AegpPlugin, Error,
	aegp::suites::{Command, Register},
};

#[derive(Debug)]
struct Plugin {}

after_effects::define_general_plugin!(Plugin);

impl AegpPlugin for Plugin {
	fn entry_point(
		_major_version: i32,
		_minor_version: i32,
		_aegp_plugin_id: after_effects::sys::AEGP_PluginID,
	) -> Result<Self, Error> {
		let command_suite = Command::new().expect("Failed to acquire CommandSuite");
		let command_id = command_suite.get_unique_command().unwrap();

		command_suite
			.insert_command(
				"114514",
				command_id,
				after_effects::aegp::MenuId::Edit,
				after_effects::aegp::MenuOrder::Top,
			)
			.unwrap();

		Ok(Self {})
	}
}
