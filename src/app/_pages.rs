pub mod home;
pub(crate) mod imprint;
pub mod login;

use crate::app::components::header::header;
use crate::app::models::session::Session;
use crate::app::models::user::User;
use crate::db::db;
use jiff::Timestamp;
use topcoat::Result;
use topcoat::asset::{Asset, asset};
use topcoat::context::Cx;
use topcoat::font::Font;
use topcoat::font::fontsource::fontsource_font;
use topcoat::l10n::locale;
use topcoat::router::{Slot, layout};
use topcoat::session::TokenHash;
use topcoat::view::{View, view};
use topcoat::{session, tailwind};

#[layout]
async fn root_layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    const LOGO: Asset = asset!("assets/logo.svg");
    const SESSION_TIMER: Asset = asset!("assets/session_timer.js");
    const GEIST: Font = fontsource_font!(GEIST, host: Asset);

    Ok(view! {
        <!DOCTYPE html>
        <html lang=(locale(cx).id()) dir=(locale(cx).id().direction())>
            <head>
                <title>"Topcoat First"</title>
                <link rel="icon" href=(LOGO) type="image/svg+xml">
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::font::link(font: GEIST)
                topcoat::runtime::script()
                topcoat::dev::script()
                <script defer="defer" src=(SESSION_TIMER)></script>
            </head>
            <body>
                header()
                <main><div class="container mx-auto px-4">(slot)</div></main>
            </body>
        </html>
    })
}

pub async fn current_user(cx: &Cx) -> Result<Option<User>> {
    Ok(current_user_with_expiry(cx)
        .await?
        .map(|(user, _expires_at)| user))
}

pub async fn current_user_with_expiry(cx: &Cx) -> Result<Option<(User, Timestamp)>> {
    let Some(hash) = session::token_hash(cx).await? else {
        return Ok(None);
    };
    load_session_user(cx, &hash).await
}

async fn load_session_user(cx: &Cx, token_hash: &TokenHash) -> Result<Option<(User, Timestamp)>> {
    let session_result = Session::get_by_token_hash(&mut db(cx), token_hash.to_vec()).await;
    match session_result {
        Ok(session) => {
            let now = jiff::Timestamp::now();
            if session.expires_at <= now {
                return Ok(None);
            }
            if session
                .revoked_at
                .is_some_and(|revoked_at| revoked_at <= now)
            {
                return Ok(None);
            }

            let user = User::get_by_id(&mut db(cx), session.user_id).await?;
            let expires_at = refresh_session(cx, session.expires_at).await?;

            Ok(Some((user, expires_at)))
        }
        Err(_) => Ok(None),
    }
}

async fn refresh_session(cx: &Cx, current_expiry: Timestamp) -> Result<Timestamp> {
    if let Some(session) = session::refresh(cx).await? {
        let expires_at = Timestamp::try_from(session.expires_at)?;
        Session::update_session_expiry(cx, session.token_hash, expires_at).await?;
        return Ok(expires_at);
    }

    Ok(current_expiry)
}
