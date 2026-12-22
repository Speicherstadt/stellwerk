//! Was aus der Meldung eines Agenten in den Aktivitätsverlauf kommt.

use stellwerk_protocol::messages::{Applied, ApplyError};

use crate::app::App;
use crate::store::{self, now};
use crate::webhook::{self, Event};

/// So viele Fehler eines `applied` werden einzeln eingetragen; der Rest als eine Zeile.
pub const MAX_ERRORS_PER_APPLIED: usize = 20;

/// Ein Fehler, wie er im Verlauf steht.
pub fn error_text(error: &ApplyError) -> String {
    match &error.folder {
        Some(folder) => format!("Folder {folder}: {}", error.message),
        None => error.message.clone(),
    }
}

/// Die Texte für den Verlauf: höchstens [`MAX_ERRORS_PER_APPLIED`] Fehler einzeln, dann einer,
/// der sagt, wie viele noch fehlen. Ein Agent kann so den Verlauf nicht mit einer Meldung füllen.
pub fn error_texts(errors: &[ApplyError]) -> Vec<String> {
    let shown = errors.iter().take(MAX_ERRORS_PER_APPLIED).map(error_text);
    let rest = errors.len().saturating_sub(MAX_ERRORS_PER_APPLIED);
    let more = (rest > 0).then(|| format!("{rest} more errors not shown"));
    shown.chain(more).collect()
}

/// Vermerkt die angewandte Revision; neue Fehler kommen in den Verlauf und an den Webhook.
pub async fn record_applied(app: &App, device_id: &str, applied: Applied) {
    let at = now();
    if let Err(err) = app
        .store()
        .set_applied(device_id, applied.revision, at)
        .await
    {
        tracing::warn!(%err, "could not record applied revision");
    }
    let new = match new_errors(app, device_id, applied.errors).await {
        Ok(new) => new,
        Err(err) => {
            tracing::warn!(%err, "could not compare the errors with the last report");
            return;
        }
    };
    for text in error_texts(&new) {
        let _ = app
            .store()
            .add_event(at, Some(device_id), None, "error", &text)
            .await;
        webhook::notify(app, Event::Error, Some(device_id), None, &text).await;
    }
}

/// Die Fehler, die in der letzten Meldung des Geräts nicht standen: Ein Fehler, der bleibt, kommt
/// mit jeder Revision und jeder Verbindung wieder und soll nur einmal auffallen.
async fn new_errors(
    app: &App,
    device_id: &str,
    errors: Vec<ApplyError>,
) -> store::Result<Vec<ApplyError>> {
    let texts: Vec<String> = errors.iter().map(error_text).collect();
    let before = app.store().replace_apply_errors(device_id, &texts).await?;
    Ok(errors
        .into_iter()
        .zip(&texts)
        .filter(|(_, text)| !before.contains(*text))
        .map(|(error, _)| error)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(n: usize) -> ApplyError {
        ApplyError {
            folder: n.is_multiple_of(2).then(|| format!("f{n}")),
            message: format!("failed {n}"),
        }
    }

    #[test]
    fn few_errors_are_listed_one_by_one() {
        let errors = [error(0), error(1)];
        assert_eq!(error_texts(&errors), ["Folder f0: failed 0", "failed 1"]);
        assert!(error_texts(&[]).is_empty());
    }

    #[test]
    fn a_thousand_errors_make_a_bounded_number_of_entries() {
        let errors: Vec<_> = (0..1_000).map(error).collect();
        let texts = error_texts(&errors);
        assert_eq!(texts.len(), MAX_ERRORS_PER_APPLIED + 1);
        assert_eq!(texts[MAX_ERRORS_PER_APPLIED - 1], "failed 19");
        assert_eq!(texts[MAX_ERRORS_PER_APPLIED], "980 more errors not shown");
    }
}
