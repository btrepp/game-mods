//! List the functions `SteamClient.Input` offers in this Steam build.

pub fn input_functions() -> String {
    "Object.keys(SteamClient.Input).sort()".to_string()
}
