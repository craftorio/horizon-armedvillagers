//! The mod's hooks: each one hands its event to the server half (`server`) or to the guard look (`look`).

use mod_api::{
    self, BuildCreativeModeTabContentsEvent, ClientHost, ClientTickPostEvent, Config, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, ConsoleLevel, Flow, Hooks, HostSide, LevelRandomHost, LevelTickPostEvent,
    LivingDamagePostEvent, LivingIncomingDamageEvent, LivingShieldBlockEvent, RegisterConfigsEvent,
    RegisterEntityLayersEvent, Registrar, RegistrationContext, RenderLivingPreEvent, RenderWornEquipmentEvent,
};

use crate::config;
use crate::look;
use crate::server;

/// Craftorio Ascension's mod id: with it loaded, guards get levels (`[levels] mode = "auto"`).
const ASCENSION: &str = "craftorio_ascension";

/// Takes one of this mod's configs. A file that does not parse is logged, and the settings from before stay.
fn take_config(host: HostSide, file: &mod_api::ConfigFile) {
    if file.mod_id != config::NAMESPACE {
        return;
    }
    if let Err(why) = config::load(&file.text) {
        let line = format!("{}: {why}; the settings from before stay", file.file);
        match host {
            HostSide::Server(host) => {
                let _ = host
                    .messages()
                    .console_log(config::NAMESPACE, ConsoleLevel::Warn, &line);
            }
            HostSide::Client(_) => eprintln!("{}: {line}", config::NAMESPACE),
        }
    }
}

#[derive(Default)]
pub struct GuardMod;

#[mod_api::horizon_mod]
impl Hooks for GuardMod {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        server::register(r, cx.mods().get(ASCENSION).is_some());
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new(config::NAMESPACE, ConfigKind::Server, config::DEFAULT).file(config::FILE));
    }

    fn config_loading(&self, host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        take_config(host, event.config);
    }

    fn config_reloading(&self, host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        take_config(host, event.config);
    }

    /// A guard's blow: the sword's damage, the config's bonus and the level's share.
    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        server::guard_blow(event);
        Flow::Continue
    }

    /// A guard's shield: the hit `living_incoming_damage` chose is blocked.
    fn living_drops(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) -> Flow {
        server::guard_drops(host, event);
        Flow::Continue
    }

    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut mod_api::UseItemOnBlockEvent<'_>) -> Flow {
        server::egg::use_on_block(host, event)
    }

    fn living_shield_block(&self, _level: &mut dyn LevelRandomHost, event: &mut LivingShieldBlockEvent<'_>) {
        server::guard_shield(event);
    }

    /// Only listens: the hit is queued, and the next level tick (which may write) answers it.
    fn living_damage_post(&self, _level: &mut dyn LevelRandomHost, event: &mut LivingDamagePostEvent<'_>) {
        server::record_hit(event);
        if event.container.health_damage() > 0.0 {
            look::mark::record_hit(u32::try_from(event.source.causing).unwrap_or(0));
        }
    }

    /// A guard with a hostile mob near it or its village may not go on sleeping.
    fn can_continue_sleeping(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::CanContinueSleepingEvent<'_>,
    ) -> Option<bool> {
        server::may_continue_sleeping(event)
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            server::tick(host, event.level);
        }
    }

    fn register_entity_layers(&self, _cx: &RegistrationContext, event: &mut RegisterEntityLayersEvent<'_>) {
        look::register_layers(event);
    }

    /// The guard spawn egg in the Spawn Eggs tab.
    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == crate::rules::egg::TAB
            && let Some(key) = mod_api::Identifier::parse(crate::rules::egg::ITEM)
                .ok()
                .and_then(|id| host.item_key(&id))
        {
            event.items.push(mod_api::ItemStack::of(key));
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        look::client_tick(host);
    }

    fn render_living_pre(&self, _host: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
        look::pre(event)
    }

    fn render_worn_equipment(&self, _host: &dyn ClientHost, event: &mut RenderWornEquipmentEvent<'_>) {
        look::worn(event);
    }
}
