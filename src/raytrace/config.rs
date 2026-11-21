use ini::Ini;
use ray::config::{Canvas, Config};

use crate::settings::Settings;

/// Translates the sidebar's ray tracer settings into the .ini format
pub fn ini_from_settings(settings: &Settings) -> Ini {
    let flag = |value: bool| if value { "true" } else { "false" };
    let mut ini = Ini::new();

    ini.with_section(Some("Canvas"))
        .set("width", settings.rt_width.to_string())
        .set("height", settings.rt_height.to_string());

    ini.with_section(Some("Feature"))
        .set("shadows", flag(settings.rt_shadows))
        .set("reflect", flag(settings.rt_reflect))
        .set("refract", flag(settings.rt_refract))
        .set("texture", flag(settings.rt_texture))
        .set("super-sample", flag(settings.rt_super_sample))
        .set("parallel", "false")
        .set("acceleration", "true");

    ini.with_section(Some("Settings"))
        .set("maximum-recursive-depth", settings.rt_max_depth.to_string())
        .set(
            "samples-per-pixel",
            settings.rt_samples_per_pixel.to_string(),
        );

    ini
}

/// The ray tracer config and canvas the sidebar currently describes
pub fn from_settings(settings: &Settings) -> Result<(Config, Canvas), String> {
    let ini = ini_from_settings(settings);
    Ok((Config::from_ini(&ini)?, Canvas::from_ini(&ini)))
}
