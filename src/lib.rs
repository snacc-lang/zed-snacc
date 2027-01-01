//! The part of the extension that runs: it finds snacc, and tells Zed how to debug what a task runs.

mod debug;
mod server;

use zed_extension_api::{
    self as zed, DebugRequest, DebugScenario, LanguageServerId, Result, TaskTemplate, Worktree,
};

struct Snacc;

impl zed::Extension for Snacc {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        server::command(id.as_ref(), worktree)
    }

    fn dap_locator_create_scenario(
        &mut self,
        locator: String,
        task: TaskTemplate,
        label: String,
        adapter: String,
    ) -> Option<DebugScenario> {
        debug::scenario(locator, task, label, adapter)
    }

    fn run_dap_locator(&mut self, _locator: String, build: TaskTemplate) -> Result<DebugRequest> {
        debug::launch(build)
    }
}

zed::register_extension!(Snacc);
