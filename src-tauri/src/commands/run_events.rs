//! The app's listener of a translation run: each [`RunEvent`] becomes the
//! Tauri event of the same name, with the same payload.

use tauri::{AppHandle, Emitter, Runtime};

use crate::llm::progress::{RunEvent, RunEvents};

pub(crate) struct AppRunEvents<R: Runtime>(pub AppHandle<R>);

impl<R: Runtime> RunEvents for AppRunEvents<R> {
    fn emit(&self, event: RunEvent) {
        // A closed window must not stop the run.
        let _ = self.0.emit(event.name(), event);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use tauri::{
        test::{mock_builder, mock_context, noop_assets},
        Listener,
    };

    use super::*;

    #[test]
    fn the_app_receives_the_event_under_its_name_with_the_bare_payload() {
        let app = mock_builder().build(mock_context(noop_assets())).unwrap();
        let received = Arc::new(Mutex::new(Vec::new()));
        let sink = received.clone();
        app.listen("h2s://llm/started", move |event| {
            sink.lock().unwrap().push(event.payload().to_string());
        });

        AppRunEvents(app.handle().clone()).emit(RunEvent::Started { count: 4 });

        assert_eq!(
            *received.lock().unwrap(),
            vec![r#"{"count":4}"#.to_string()]
        );
    }
}
