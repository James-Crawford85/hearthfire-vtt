use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use futures::{SinkExt, StreamExt};
use hearth_core::{ClientMsg, Op, ServerMsg, User};
use tokio::sync::broadcast::error::RecvError;

use crate::state::AppState;

pub async fn handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> Response {
    ws.max_message_size(2 * 1024 * 1024).on_upgrade(move |socket| connection(socket, state))
}

fn encode(msg: &ServerMsg) -> Message {
    Message::Text(serde_json::to_string(msg).expect("server messages serialize").into())
}

async fn send<S: SinkExt<Message> + Unpin>(sink: &mut S, msg: &ServerMsg) -> bool {
    sink.send(encode(msg)).await.is_ok()
}

/// Why a client can't join, if it can't, with the error code. A tool that names its protocol
/// must speak the server's; anything else must be the server's version exactly.
pub fn join_refusal(req: &hearth_core::protocol::JoinRequest) -> Option<(String, &'static str)> {
    if let Some(p) = req.protocol {
        let server = hearth_core::PROTOCOL;
        if p == server {
            return None;
        }
        let v = env!("CARGO_PKG_VERSION");
        return Some((format!("This game runs Hearthfire {v} (protocol {server}), but this program speaks protocol {p}. Update the older one."), "protocol_mismatch"));
    }
    version_mismatch(req.version.as_deref()).map(|m| (m, "version_mismatch"))
}

/// Why a client of this version can't join, if it can't: it must match the server's exactly.
pub fn version_mismatch(client: Option<&str>) -> Option<String> {
    let server = env!("CARGO_PKG_VERSION");
    match client.map(str::trim) {
        Some(v) if v == server => None,
        Some(v) if !v.is_empty() => Some(format!("This game runs Hearthfire {server}, but this page is Hearthfire {v}. Reload the page to update it.")),
        _ => Some(format!("This game was updated to Hearthfire {server}. Reload the page to update it.")),
    }
}

async fn connection(socket: WebSocket, state: Arc<AppState>) {
    let (mut sink, mut stream) = socket.split();

    // ---- handshake: the first message must be `join`
    let first = tokio::time::timeout(Duration::from_secs(30), stream.next()).await;
    let req = match first {
        Ok(Some(Ok(Message::Text(t)))) => match serde_json::from_str::<ClientMsg>(t.as_str()) {
            Ok(ClientMsg::Join(req)) => req,
            _ => {
                let _ = send(&mut sink, &ServerMsg::Error { message: "expected join".into(), code: None }).await;
                return;
            }
        },
        _ => return,
    };
    // A client must run the same version of Hearthfire as the server: a page left open while the
    // server was updated (or anything else out of date) is told to reload instead of joining.
    if let Some((message, code)) = join_refusal(&req) {
        let _ = send(&mut sink, &ServerMsg::Error { message, code: Some(code.into()) }).await;
        return;
    }
    let joined = match state.join(req).await {
        Ok(j) => j,
        Err(message) => {
            let _ = send(&mut sink, &ServerMsg::Error { message, code: None }).await;
            return;
        }
    };
    let mut user = joined.user;

    // Subscribe while holding the world lock so no event slips between the
    // snapshot and the subscription (all writers broadcast under the lock).
    let conn = state.next_conn_id();
    let (welcome, mut rx) = {
        let world = state.world.read().await;
        let rx = state.tx.subscribe();
        state.online.lock().unwrap().insert(conn, user.id.clone());
        let welcome = ServerMsg::Welcome {
            user: user.clone(),
            world: world.view_for(&user),
            packages: state.packages_for(&world),
            online: state.online_ids(),
            session: joined.session.clone(),
            must_change_password: joined.must_change_password,
        };
        (welcome, rx)
    };
    tracing::info!(user = %user.name, role = ?user.role, "joined");
    if send(&mut sink, &welcome).await {
        state.broadcast_presence();
        run(&state, &mut user, &joined.session, &mut sink, &mut stream, &mut rx).await;
    }

    state.online.lock().unwrap().remove(&conn);
    state.broadcast_presence();
    tracing::info!(user = %user.name, "left");
}

async fn run<S, R>(
    state: &AppState,
    user: &mut User,
    session: &str,
    sink: &mut S,
    stream: &mut R,
    rx: &mut tokio::sync::broadcast::Receiver<Arc<crate::state::Event>>,
) where
    S: SinkExt<Message> + Unpin,
    R: StreamExt<Item = Result<Message, axum::Error>> + Unpin,
{
    loop {
        tokio::select! {
            incoming = stream.next() => {
                let text = match incoming {
                    Some(Ok(Message::Text(t))) => t,
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => return,
                    Some(Ok(_)) => continue,
                };
                let msg = match serde_json::from_str::<ClientMsg>(text.as_str()) {
                    Ok(m) => m,
                    Err(e) => {
                        if !send(sink, &ServerMsg::Error { message: format!("bad message: {e}"), code: None }).await {
                            return;
                        }
                        continue;
                    }
                };
                let user: &User = user;
                let (req, result) = match msg {
                    ClientMsg::Join(_) => (None, Err("already joined".to_string())),
                    ClientMsg::Logout => {
                        state.end_session(session);
                        return;
                    }
                    ClientMsg::Op { op, req } => (req, state.submit(user, op).await),
                    ClientMsg::Chat { content, speaker_actor } => (None, state.chat(user, &content, speaker_actor).await),
                    ClientMsg::Roll { formula, flavor, actor_id, gm_only } => {
                        (None, state.roll(user, &formula, flavor, actor_id, gm_only).await)
                    }
                    ClientMsg::RollInitiative { ids } => (None, state.roll_initiative(user, ids).await),
                    ClientMsg::DrawTable { id, gm_only } => (None, state.draw_table(user, &id, gm_only).await),
                    ClientMsg::UseAction { actor_id, item_id, action, options, gm_only } => {
                        (None, state.use_action(user, &actor_id, item_id, &action, options, gm_only).await)
                    }
                    ClientMsg::Rest { actor_id, kind } => (None, state.rest(user, &actor_id, &kind).await),
                    ClientMsg::Advance { actor_id, request } => (None, state.advance(user, &actor_id, request).await),
                    ClientMsg::CreationRoll { actor_id, step, method } => (None, state.creation_roll(user, &actor_id, &step, &method).await),
                    ClientMsg::CreationApply { actor_id, step, method, assign } => (None, state.creation_apply(user, &actor_id, &step, &method, &assign).await),
                    ClientMsg::Regress { actor_id, item_id, all } => (None, state.regress(user, &actor_id, &item_id, all).await),
                    ClientMsg::Explore { scene_id, fog } => (None, state.explore(user, &scene_id, fog).await),
                    ClientMsg::Emit { channel, payload, to } => {
                        state.emit(user, channel, payload, to);
                        (None, Ok(()))
                    }
                    ClientMsg::SetPassword { current, new } => match state.set_password(user, current, new).await {
                        Ok(()) => {
                            if !send(sink, &ServerMsg::PasswordChanged).await {
                                return;
                            }
                            (None, Ok(()))
                        }
                        Err(e) => (None, Err(e)),
                    },
                    ClientMsg::Admin(action) => match state.admin(user, action).await {
                        Ok(message) => {
                            if !send(sink, &ServerMsg::Notice { message }).await {
                                return;
                            }
                            (None, Ok(()))
                        }
                        Err(e) => (None, Err(e)),
                    },
                };
                if let Err(reason) = result {
                    if !send(sink, &ServerMsg::Rejected { req, reason }).await {
                        return;
                    }
                }
            }
            event = rx.recv() => {
                match event {
                    Ok(ev) => {
                        // Keep this connection's view of its own account current
                        // (role changes take effect at once; removal disconnects).
                        if let ServerMsg::Applied { op, .. } = &ev.msg {
                            match op {
                                Op::UserUpsert { user: u } if u.id == user.id => *user = u.clone(),
                                Op::UserDelete { id } if *id == user.id => {
                                    let _ = send(sink, &ServerMsg::Error { message: "Your account was removed by the GM.".into(), code: None }).await;
                                    return;
                                }
                                _ => {}
                            }
                        }
                        if ev.wants(user) && !send(sink, &ev.msg).await {
                            return;
                        }
                    }
                    Err(RecvError::Lagged(n)) => {
                        // The client fell behind; it reconnects and gets a fresh snapshot.
                        tracing::warn!(user = %user.name, skipped = n, "client lagged, resyncing");
                        let _ = send(sink, &ServerMsg::Error { message: "resync".into(), code: None }).await;
                        return;
                    }
                    Err(RecvError::Closed) => return,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hearth_core::protocol::JoinRequest;

    #[test]
    fn tools_join_by_protocol_and_pages_by_version() {
        let page = |v: &str| JoinRequest { version: Some(v.into()), ..Default::default() };
        assert!(join_refusal(&page(env!("CARGO_PKG_VERSION"))).is_none());
        assert_eq!(join_refusal(&page("0.0.1")).unwrap().1, "version_mismatch");
        assert_eq!(join_refusal(&JoinRequest::default()).unwrap().1, "version_mismatch");
        let tool = |p: u32| JoinRequest { protocol: Some(p), version: Some("9.9.9".into()), ..Default::default() };
        assert!(join_refusal(&tool(hearth_core::PROTOCOL)).is_none(), "any version, same protocol");
        assert_eq!(join_refusal(&tool(hearth_core::PROTOCOL + 1)).unwrap().1, "protocol_mismatch");
    }
}
