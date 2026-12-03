use laravel::console::{Choice, Console, PromptError, command};
use laravel::container::Inject;
use laravel::db::DatabaseManager;

use crate::actions::larapaper_import::{self, Account, ImportError, Source};

/// Import a larapaper user with their devices, screens and playlists.
#[command("import:larapaper")]
async fn import_larapaper(
    /// The larapaper SQLite file, or a postgres:// URL of its database.
    source: String,
    /// The email of the larapaper user to import; asked for when larapaper has several users.
    #[arg(long)]
    user: Option<String>,
    /// Import even if larapaper seems to be running, replacing the devices and screens already here.
    #[arg(long)]
    force: bool,
    database: Inject<DatabaseManager>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let connection = match larapaper_import::open(&database, &Source::parse(&source), force).await {
        Ok(connection) => connection,
        Err(error) => return refuse(error, console),
    };
    let accounts = larapaper_import::accounts(&connection).await?;
    let Some(account) = choose_account(&accounts, user.as_deref(), console).await? else {
        return Ok(1);
    };

    let report = match larapaper_import::import(&connection, &account, force).await {
        Ok(report) => report,
        Err(error) => return refuse(error, console),
    };

    console.line(format!(
        "Imported {} with {} device(s), {} device log(s), {} screen(s) and {} playlist item(s).",
        account.email, report.devices, report.device_logs, report.screens, report.playlist_items
    ));
    if !report.skipped.is_empty() {
        console.new_line();
        console.line("Skipped:");
        for skipped in &report.skipped {
            console.line(format!("  - {skipped}"));
        }
    }
    for warning in &report.warnings {
        console.warn(warning);
    }
    let others: Vec<&str> = accounts
        .iter()
        .filter(|other| other.id != account.id)
        .map(|other| other.email.as_str())
        .collect();
    if !others.is_empty() {
        console.info(format!(
            "The devices and plugins of {} weren't imported.",
            others.join(", ")
        ));
    }
    console.info(
        "Larapaper's sleep mode, mirroring, pause, cloud proxy and text scale settings have no OxidePaper equivalent and \
         weren't imported.",
    );

    Ok(0)
}

/// The user named by `--user`, the only user, or the one picked from a list.
async fn choose_account(
    accounts: &[Account],
    email: Option<&str>,
    console: &mut Console,
) -> laravel::Result<Option<Account>> {
    if let Some(email) = email {
        let account = accounts
            .iter()
            .find(|account| account.email.eq_ignore_ascii_case(email));
        if account.is_none() {
            console.error(format!("No larapaper user has the email {email}."));
            list(accounts, console);
        }
        return Ok(account.cloned());
    }

    match accounts {
        [] => {
            console.error("The larapaper database has no users.");
            Ok(None)
        }
        [account] => Ok(Some(account.clone())),
        _ => {
            list(accounts, console);

            let choices = accounts
                .iter()
                .map(|account| Choice::new(account.email.clone(), account.email.clone()).hint(summary(account)));
            let email = match console
                .choice("Which larapaper user do you want to import?", choices)
                .await
            {
                Ok(email) => email,
                Err(PromptError::NonInteractive(_)) => {
                    console.error("Larapaper has several users. Pass --user=<email> to choose which one to import.");
                    return Ok(None);
                }
                Err(error) => return Err(error.into()),
            };

            Ok(accounts.iter().find(|account| account.email == email).cloned())
        }
    }
}

fn list(accounts: &[Account], console: &mut Console) {
    console.table(
        ["Email", "Name", "Devices", "Plugins"],
        accounts.iter().map(|account| {
            [
                account.email.clone(),
                account.name.clone(),
                account.devices.to_string(),
                account.plugins.to_string(),
            ]
        }),
    );
}

fn summary(account: &Account) -> String {
    format!(
        "{}, {} device(s), {} plugin(s)",
        account.name, account.devices, account.plugins
    )
}

fn refuse(error: ImportError, console: &mut Console) -> laravel::Result<u8> {
    match error {
        ImportError::Refused(reason) => {
            console.error(reason);
            Ok(1)
        }
        ImportError::Database(error) => Err(error),
    }
}
