use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin};

struct TemplatePlugin;

impl Plugin for TemplatePlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: env!("CARGO_PKG_AUTHORS")
                .split(':')
                .filter(|author| !author.is_empty())
                .map(Into::into)
                .collect(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        tracing::info!(
            "{} v{} loaded",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        );
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        tracing::info!("{} unloaded", env!("CARGO_PKG_NAME"));
        Ok(())
    }
}

register_plugin!(TemplatePlugin);
