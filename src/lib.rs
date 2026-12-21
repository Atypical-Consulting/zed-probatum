use std::fs;

use zed_extension_api::{
    self as zed, serde_json, settings::LspSettings, Architecture, LanguageServerId,
    LanguageServerInstallationStatus as Status, Os, Result,
};

const REPOSITORY: &str = "Atypical-Consulting/Probatum";
const SERVER: &str = "Microsoft.CodeAnalysis.LanguageServer";
const INSTALL_PREFIX: &str = "server-";

struct Probatum;

impl zed::Extension for Probatum {
    fn new() -> Self {
        Probatum
    }

    /// The server of the latest release of Probatum. With `lsp.csharp-probatum.binary.path`, Zed does not call this.
    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: install(id)?,
            args: vec!["--stdio".into(), "--autoLoadProjects".into()],
            env: Default::default(),
        })
    }

    /// The options that the server asks for, such as `csharp|inlay_hints.csharp_enable_inlay_hints_for_types`.
    fn language_server_workspace_configuration(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        // Zed does not know the commands behind these code lenses.
        let mut options = serde_json::json!({
            "csharp|code_lens.dotnet_enable_references_code_lens": false,
            "csharp|code_lens.dotnet_enable_tests_code_lens": false,
        });
        if let Some(serde_json::Value::Object(user)) =
            LspSettings::for_worktree(id.as_ref(), worktree)?.settings
        {
            options.as_object_mut().unwrap().extend(user);
        }
        Ok(Some(options))
    }
}

fn install(id: &LanguageServerId) -> Result<String> {
    let (os, architecture) = zed::current_platform();
    let os_name = match os {
        Os::Windows => "win",
        Os::Linux => "linux",
        Os::Mac => "osx",
    };
    let architecture = match architecture {
        Architecture::X8664 => "x64",
        Architecture::Aarch64 => "arm64",
        Architecture::X86 => return Err("Probatum has no 32-bit language server".into()),
    };
    let suffix = if os == Os::Windows { ".exe" } else { "" };
    let server_in = |directory: &str| format!("{directory}/{SERVER}{suffix}");

    zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);
    let release = match zed::latest_github_release(
        REPOSITORY,
        zed::GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    ) {
        Ok(release) => release,
        // Offline: the installed version still works.
        Err(error) => {
            return installed()
                .map(|directory| server_in(&directory))
                .find(|server| fs::metadata(server).is_ok())
                .ok_or(error)
        }
    };

    let directory = format!("{INSTALL_PREFIX}{}", release.version);
    let server = server_in(&directory);
    if fs::metadata(&server).is_err() {
        let name = format!("probatum-language-server-{os_name}-{architecture}.zip");
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == name)
            .ok_or_else(|| {
                format!(
                    "The release {} of Probatum has no {name}: set lsp.{id}.binary.path to a local build",
                    release.version
                )
            })?;
        zed::set_language_server_installation_status(id, &Status::Downloading);
        zed::download_file(
            &asset.download_url,
            &directory,
            zed::DownloadedFileType::Zip,
        )?;
        zed::make_file_executable(&server)?;
        for old in installed().filter(|old| *old != directory) {
            fs::remove_dir_all(old).ok();
        }
    }
    Ok(server)
}

/// The folders of the downloaded versions, in the working folder of the extension.
fn installed() -> impl Iterator<Item = String> {
    fs::read_dir(".")
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with(INSTALL_PREFIX))
}

zed::register_extension!(Probatum);
