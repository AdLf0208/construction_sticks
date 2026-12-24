//! Construction Sticks for Horizon — slice 1, the plane fill.
//!
//! A construction stick right-clicked on a block fills the plane of the clicked face
//! with copies of the clicked block, bounded by the stick's tier and the player's
//! supply; every placed block costs one item of that block's kind and one durability.
//!
//! [`runtime`] is the pure planner (byte-identical to the pre-migration file, and
//! unit-tested on its own); [`support`] is the glue that reads the world, the
//! inventory and the clicked state, writes the blocks and wears the stick. This file
//! is the one `impl Hooks`: the item part that answers a right click, attached to the
//! five sticks the package's content declares.

pub mod runtime;
pub mod support;

use mod_api::{
    ComponentTypesEvent, Flow, Hooks, HostSide, RegisterCommandsEvent, RegisterConfigsEvent,
    Registrar, RegistrationContext, RunModCommandEvent, ServerHost,
};

/// The mod has no state of its own: every number is in the stick's tier
/// ([`runtime`]) and everything else is derived from the click.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attach the stick behaviour to the five stick items the content declares.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        support::register_sticks(registrar);
    }

    /// Declare the stick's option components (`match`, `lock`, `direction`,
    /// `replace`, `random`, `upgrades`) before content loads: a component the
    /// game does not know cannot be written on a stack or read from one.
    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        support::declare_components(event.types);
    }

    /// Register the port's config file (`constructionstick-common.toml`): the
    /// game writes the upstream defaults where it is missing and watches it
    /// for changes, which the stick's use reads per click.
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        support::register_configs(event.configs);
    }

    /// The `/constructionstick last` readout in the server's command tree.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event.commands);
    }

    /// Run the readout and take it, or leave another command alone.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }

    /// The client half of the option action: the port's option keys cycle the
    /// held stick's options through its own payload channel (upstream
    /// `KeybindHandler`).
    fn client_tick_pre(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _event: &mut mod_api::ClientTickPreEvent,
    ) {
        support::option_key(host);
    }
}
