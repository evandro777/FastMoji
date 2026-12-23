//! Wayland automatic paste through the RemoteDesktop portal, with keyboard-only consent.
use std::{cell::RefCell, rc::Rc, time::Duration};

use ashpd::desktop::{
    Session,
    remote_desktop::{DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions},
};
use futures_util::{
    StreamExt,
    future::{AbortHandle, Abortable},
};

pub enum State {
    Unavailable,
    Available(Rc<RemoteDesktop>),
    Requesting,
    Ready(Rc<Keyboard>),
    Denied(Rc<RemoteDesktop>),
}

pub async fn probe() -> State {
    if let Ok(portal) = RemoteDesktop::new().await
        && portal
            .available_device_types()
            .await
            .is_ok_and(|types| types.contains(DeviceType::Keyboard))
    {
        State::Available(Rc::new(portal))
    } else {
        State::Unavailable
    }
}

pub struct Keyboard {
    pub portal: Rc<RemoteDesktop>,
    session: Session<RemoteDesktop>,
    closed_watch: RefCell<Option<AbortHandle>>,
}

impl Keyboard {
    pub async fn authorize(portal: Rc<RemoteDesktop>) -> Result<Option<Self>, ashpd::Error> {
        let session = portal.create_session(Default::default()).await?;
        let result = async {
            portal
                .select_devices(
                    &session,
                    SelectDevicesOptions::default().set_devices(Some(DeviceType::Keyboard.into())),
                )
                .await?
                .response()?;
            let response = portal.start(&session, None, Default::default()).await?.response()?;
            Ok(response.devices().contains(DeviceType::Keyboard))
        }
        .await;
        if matches!(result, Ok(true)) {
            return Ok(Some(Self {
                portal,
                session,
                closed_watch: RefCell::new(None),
            }));
        }
        let _ = session.close().await;
        result.map(|_| None)
    }

    pub async fn wait_closed(&self) -> bool {
        let (handle, registration) = AbortHandle::new_pair();
        self.closed_watch.replace(Some(handle));
        Abortable::new(
            async {
                if let Ok(closed) = self.session.receive_closed().await {
                    futures_util::pin_mut!(closed);
                    closed.next().await.is_some()
                } else {
                    false
                }
            },
            registration,
        )
        .await
        .unwrap_or(false)
    }

    pub async fn close(&self) {
        if let Some(handle) = self.closed_watch.borrow_mut().take() {
            handle.abort();
        }
        let _ = self.session.close().await;
    }

    pub async fn paste(&self, still_hidden: impl Fn() -> bool) -> Result<(), ashpd::Error> {
        const CTRL: i32 = 0xffe3;
        const V: i32 = b'v' as i32;
        let key = |symbol, state| {
            self.portal
                .notify_keyboard_keysym(&self.session, symbol, state, Default::default())
        };
        if !still_hidden() {
            return Ok(());
        }
        if let Err(error) = key(CTRL, KeyState::Pressed).await {
            let _ = key(CTRL, KeyState::Released).await;
            return Err(error);
        }
        async_io::Timer::after(Duration::from_millis(15)).await;
        let result = if still_hidden() {
            let pressed = key(V, KeyState::Pressed).await;
            async_io::Timer::after(Duration::from_millis(15)).await;
            let released = key(V, KeyState::Released).await;
            pressed.and(released)
        } else {
            Ok(())
        };
        async_io::Timer::after(Duration::from_millis(15)).await;
        // Release Control even when an intervening event fails or the picker reopens.
        let released = key(CTRL, KeyState::Released).await;
        result.and(released)
    }
}
