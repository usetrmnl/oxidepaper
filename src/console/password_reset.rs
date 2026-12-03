use laravel::console::{Console, PromptError, command};

use crate::actions::admin;

/// Set a new admin password after forgetting it, turning off two-factor authentication.
#[command("password:reset")]
async fn password_reset(
    /// Turn the password off instead, so anyone who can reach OxidePaper is logged in automatically.
    #[arg(long)]
    remove: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if remove {
        let admin = admin::reset_password(None).await?;
        console.success(format!(
            "The password of {} is turned off, and so is two-factor authentication. Set a new one under Settings → \
             Security.",
            admin.email
        ));
        return Ok(0);
    }

    let password = match ask_password(console).await {
        Ok(password) => password,
        Err(PromptError::NonInteractive(_)) => {
            console.error("Run password:reset in an interactive terminal, or pass --remove to turn the password off.");
            return Ok(1);
        }
        Err(error) => return Err(error.into()),
    };

    let admin = admin::reset_password(Some(&password)).await?;
    console.success(format!(
        "Log in as {} with the new password. Two-factor authentication is turned off; turn it on again under \
         Settings → Security.",
        admin.email
    ));

    Ok(0)
}

async fn ask_password(console: &mut Console) -> Result<String, PromptError> {
    let password = console
        .password("New password")
        .required(true)
        .validate(|password: &String| {
            if password.chars().count() >= 8 {
                Ok(())
            } else {
                Err("Use at least eight characters.")
            }
        })
        .await?;

    console
        .password("Confirm the password")
        .required(true)
        .validate(move |confirmation: &String| {
            if *confirmation == password {
                Ok(())
            } else {
                Err("The passwords don't match.")
            }
        })
        .await
}
