//! Device hand-off: carry on listening on another of your devices, Spotify-style,
//! without anyone else's servers (phase 2 of `docs/plans/cross-device-resume.md`).
//!
//! Each installation has a device key (an Ed25519 key kept in the keychain); its
//! public half is the device id. Two devices pair once with a short code
//! ([`pairing`]) and from then on only accept each other. They talk over iroh: QUIC
//! connections dialled by device id, found on the LAN by mDNS, otherwise through
//! the relay and direct addresses learnt at pairing ([`node`]). The relay is our own
//! `iroh-relay` (`deploy/iroh-relay/`) or none; iroh's public relays and its DNS
//! address lookup are never used.
//!
//! The protocol ([`messages`]) is a handful of requests: what are you playing,
//! pause, take over (send what you play, then pause), play this here. What is sent is
//! the state Music Together's `RoomState` carries: queue, index, position, playing,
//! repeat, shuffle, plus the device name.

mod friends_net;
pub mod messages;
pub mod node;
pub mod pairing;

pub use friends_net::FriendsSetup;
pub use messages::{PROTOCOL_VERSION, PeerInfo, Snapshot};
pub use node::{
    Action, Event, HandoffNode, NodeConfig, PairError, PairedDevice, PairingOffer, now_unix_ms,
};
pub use pairing::{PairInput, PairingLink, display_code, normalize_code};

/// A new device key (hex; stored as a secret, never logged).
pub fn new_device_key() -> String {
    let key = iroh::SecretKey::generate();
    hex(&key.to_bytes())
}

/// The key's bytes, if it is a valid stored key.
pub fn parse_device_key(stored: &str) -> Option<[u8; 32]> {
    let stored = stored.trim();
    if stored.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(stored.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
}

/// The device id (hex public key) of a stored key.
pub fn device_id(key: &[u8; 32]) -> String {
    iroh::SecretKey::from_bytes(key).public().to_string()
}

/// A device id shortened for display (`3f2a…9c01`).
pub fn short_id(id: &str) -> String {
    if id.len() > 12 && id.is_ascii() {
        format!("{}…{}", &id[..4], &id[id.len() - 4..])
    } else {
        id.to_owned()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::together::TogetherTrack;

    #[track_caller]
    fn wait_for<T>(node: &HandoffNode, mut f: impl FnMut(Event) -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            for event in node.poll_events() {
                if let Some(v) = f(event) {
                    return v;
                }
            }
            assert!(Instant::now() < deadline, "timed out");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn config(name: &str, paired: Vec<PairedDevice>) -> (NodeConfig, String) {
        let key = parse_device_key(&new_device_key()).unwrap();
        let id = device_id(&key);
        (
            NodeConfig {
                secret_key: key,
                name: name.into(),
                // No relay, no mDNS: localhost only (the tests have no network).
                relay_url: None,
                paired,
                local_discovery: false,
                service_name: "cratetune-test".into(),
                port: 0,
            },
            id,
        )
    }

    /// Where a node listens, as a paired device record (localhost).
    fn record(node: &HandoffNode, name: &str) -> PairedDevice {
        let (_, addrs) = node.reachable();
        PairedDevice {
            id: node.id(),
            name: name.into(),
            relay_url: None,
            addrs: addrs
                .into_iter()
                .filter(|a| a.is_ipv4())
                .map(|a| std::net::SocketAddr::from(([127, 0, 0, 1], a.port())))
                .collect(),
            paired_at_unix_ms: 1,
        }
    }

    fn track(id: &str) -> TogetherTrack {
        TogetherTrack {
            id: id.into(),
            title: format!("Song {id}"),
            artists: vec!["Artist".into()],
            duration_sec: 200,
            thumbnail_url: None,
            ..TogetherTrack::default()
        }
    }

    #[test]
    fn device_keys() {
        let key = new_device_key();
        assert_eq!(key.len(), 64);
        let bytes = parse_device_key(&key).unwrap();
        assert_eq!(device_id(&bytes), device_id(&bytes));
        assert_eq!(device_id(&bytes).len(), 64);
        assert_ne!(device_id(&bytes), key, "the id is the public half");
        assert_ne!(new_device_key(), key);
        assert_eq!(parse_device_key("zz"), None);
        assert_eq!(parse_device_key(&"g".repeat(64)), None);
        assert_eq!(short_id(&"ab".repeat(32)), "abab…abab");
    }

    /// Two devices paired with each other on localhost (relay disabled): one asks
    /// what the other plays, takes over (the other is told to pause), sends
    /// playback back ("play on"), pauses it; an unpaired device is turned away.
    #[test]
    fn take_over_between_two_devices() {
        let (cfg_a, _) = config("MacBook", Vec::new());
        let (cfg_b, _) = config("Desktop", Vec::new());
        let a = HandoffNode::start(cfg_a).unwrap();
        let b = HandoffNode::start(cfg_b).unwrap();
        a.set_paired(&[record(&b, "Desktop")]);
        b.set_paired(&[record(&a, "MacBook")]);

        // Nothing playing yet.
        a.query(&b.id());
        let status = wait_for(&a, |e| match e {
            Event::Status { result, .. } => Some(result),
            _ => None,
        });
        assert_eq!(status, Ok(None));

        // B plays; A asks, then takes over.
        b.set_snapshot(Some(Snapshot {
            queue: vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")],
            current_index: 1,
            is_playing: true,
            position_ms: 60_000,
            repeat_mode: 2,
            ..Snapshot::default()
        }));
        a.query(&b.id());
        let (id, status) = wait_for(&a, |e| match e {
            Event::Status { id, result } => Some((id, result)),
            _ => None,
        });
        assert_eq!(id, b.id());
        let snapshot = status.unwrap().unwrap();
        assert_eq!(snapshot.device_name, "Desktop");
        assert_eq!(snapshot.current().unwrap().id, "bbbbbbbbbbb");
        assert!(snapshot.position_ms >= 60_000 && snapshot.last_played_unix_ms > 0);

        a.take_over(&b.id());
        let taken = wait_for(&a, |e| match e {
            Event::TookOver { snapshot, .. } => Some(snapshot),
            Event::Failed { error, .. } => panic!("{error}"),
            _ => None,
        });
        assert_eq!(taken.queue.len(), 2);
        assert_eq!(taken.repeat_mode, 2);
        assert!(taken.position_ms >= 60_000);
        let from = wait_for(&b, |e| match e {
            Event::PauseRequested { from } => Some(from),
            _ => None,
        });
        assert_eq!(from, a.id());

        // A sends it back: B is asked to play it, A hears it went through.
        a.play_on(&b.id(), taken.clone());
        wait_for(&a, |e| matches!(e, Event::Sent { .. }).then_some(()));
        let (from, played) = wait_for(&b, |e| match e {
            Event::PlayRequested { from, snapshot } => Some((from, snapshot)),
            _ => None,
        });
        assert_eq!(from, a.id());
        assert_eq!(played, taken);
        a.pause(&b.id());
        wait_for(&b, |e| {
            matches!(e, Event::PauseRequested { .. }).then_some(())
        });

        // The names / addresses each learnt arrive as updates (B learnt A's name was
        // already right; nothing else to check beyond "no errors").
        a.poll_events();

        // A third device B doesn't know: refused, whatever it asks.
        let (cfg_c, _) = config("Stranger", Vec::new());
        let c = HandoffNode::start(cfg_c).unwrap();
        c.set_paired(&[record(&b, "Desktop")]);
        c.take_over(&b.id());
        let error = wait_for(&c, |e| match e {
            Event::Failed { action, error, .. } => Some((action, error)),
            Event::TookOver { .. } => panic!("an unpaired device took over"),
            _ => None,
        });
        assert_eq!(error.0, Action::TakeOver);
        std::thread::sleep(Duration::from_millis(200));
        assert!(
            b.poll_events()
                .iter()
                .all(|e| !matches!(e, Event::PauseRequested { .. })),
            "B paused for a stranger"
        );

        // Unpairing tells the other side.
        b.unpair(&a.id());
        let gone = wait_for(&a, |e| match e {
            Event::Unpaired { id } => Some(id),
            _ => None,
        });
        assert_eq!(gone, b.id());
    }

    /// Pairing with the code and link one device shows: both remember each other
    /// and can then talk; a wrong code fails without pairing, and the shower stops
    /// after too many tries.
    #[test]
    fn pairing_by_code_round_trip() {
        let (cfg_a, _) = config("MacBook", Vec::new());
        let (cfg_b, _) = config("Desktop", Vec::new());
        let a = HandoffNode::start(cfg_a).unwrap();
        let b = HandoffNode::start(cfg_b).unwrap();
        let localhost = |link: &PairingLink| PairingLink {
            addrs: record(&a, "").addrs,
            ..link.clone()
        };

        // Not showing a code: nothing to pair with.
        let offer = a.start_pairing();
        a.cancel_pairing();
        b.pair(PairInput::Link(localhost(&offer.link)));
        let error = wait_for(&b, |e| match e {
            Event::PairFailed(e) => Some(e),
            Event::Paired(_) => panic!("paired without a code shown"),
            _ => None,
        });
        assert_eq!(error, PairError::NotPairing);

        // A wrong code.
        let offer = a.start_pairing();
        assert_eq!(offer.code.len(), pairing::CODE_LEN);
        assert_eq!(offer.link.id, a.id());
        let mut wrong = localhost(&offer.link);
        wrong.code = if offer.code == "AAAAAAAA" {
            "BBBBBBBB".into()
        } else {
            "AAAAAAAA".into()
        };
        b.pair(PairInput::Link(wrong.clone()));
        let error = wait_for(&b, |e| match e {
            Event::PairFailed(e) => Some(e),
            Event::Paired(_) => panic!("paired with a wrong code"),
            _ => None,
        });
        assert_eq!(error, PairError::WrongCode);

        // The right one: both sides pair.
        b.pair(PairInput::parse(&localhost(&offer.link).to_link()).unwrap());
        let on_b = wait_for(&b, |e| match e {
            Event::Paired(d) => Some(d),
            Event::PairFailed(e) => panic!("{e:?}"),
            _ => None,
        });
        let on_a = wait_for(&a, |e| match e {
            Event::Paired(d) => Some(d),
            _ => None,
        });
        assert_eq!(on_b.id, a.id());
        assert_eq!(on_b.name, "MacBook");
        assert_eq!(on_a.id, b.id());
        assert_eq!(on_a.name, "Desktop");
        assert!(!on_a.addrs.is_empty());
        // The code is used up.
        b.pair(PairInput::Link(localhost(&offer.link)));
        assert_eq!(
            wait_for(&b, |e| match e {
                Event::PairFailed(e) => Some(e),
                _ => None,
            }),
            PairError::NotPairing
        );
        // Paired: they talk (with the addresses pairing gave; localhost here).
        a.set_paired(&[record(&b, &on_a.name)]);
        b.set_paired(&[record(&a, &on_b.name)]);
        a.query(&b.id());
        assert_eq!(
            wait_for(&a, |e| match e {
                Event::Status { result, .. } => Some(result),
                _ => None,
            }),
            Ok(None)
        );

        // Too many wrong codes: the shower gives up and says so.
        let (cfg_c, _) = config("Laptop", Vec::new());
        let c = HandoffNode::start(cfg_c).unwrap();
        let offer = a.start_pairing();
        let mut wrong = localhost(&offer.link);
        wrong.code = if offer.code == "AAAAAAAA" {
            "BBBBBBBB".into()
        } else {
            "AAAAAAAA".into()
        };
        for _ in 0..pairing::MAX_ATTEMPTS {
            c.pair(PairInput::Link(wrong.clone()));
            wait_for(&c, |e| match e {
                Event::PairFailed(e) => Some(e),
                _ => None,
            });
        }
        wait_for(&a, |e| matches!(e, Event::PairingEnded).then_some(()));
        c.pair(PairInput::Link(localhost(&offer.link)));
        assert_eq!(
            wait_for(&c, |e| match e {
                Event::PairFailed(e) => Some(e),
                Event::Paired(_) => panic!("paired after too many tries"),
                _ => None,
            }),
            PairError::NotPairing
        );
    }

    /// Through a relay only (no direct addresses known): run an `iroh-relay` (e.g.
    /// `iroh-relay --dev`, or `deploy/iroh-relay/`) and
    /// `MUSIC_TEST_IROH_RELAY=http://127.0.0.1:3340 cargo test -- --ignored via_a_relay`.
    #[test]
    #[ignore]
    fn take_over_via_a_relay() {
        let relay = std::env::var("MUSIC_TEST_IROH_RELAY").expect("MUSIC_TEST_IROH_RELAY");
        let (mut cfg_a, _) = config("A", Vec::new());
        let (mut cfg_b, _) = config("B", Vec::new());
        cfg_a.relay_url = Some(relay.clone());
        cfg_b.relay_url = Some(relay.clone());
        let a = HandoffNode::start(cfg_a).unwrap();
        let b = HandoffNode::start(cfg_b).unwrap();
        // Wait until both sit on the relay.
        let deadline = Instant::now() + Duration::from_secs(20);
        while a.reachable().0.is_none() || b.reachable().0.is_none() {
            assert!(Instant::now() < deadline, "not connected to the relay");
            std::thread::sleep(Duration::from_millis(50));
        }
        let only_relay = |node: &HandoffNode| PairedDevice {
            id: node.id(),
            name: "x".into(),
            relay_url: node.reachable().0,
            addrs: Vec::new(),
            paired_at_unix_ms: 1,
        };
        a.set_paired(&[only_relay(&b)]);
        b.set_paired(&[only_relay(&a)]);
        b.set_snapshot(Some(Snapshot {
            queue: vec![track("aaaaaaaaaaa")],
            is_playing: true,
            position_ms: 1_000,
            ..Snapshot::default()
        }));
        a.take_over(&b.id());
        let taken = wait_for(&a, |e| match e {
            Event::TookOver { snapshot, .. } => Some(snapshot),
            Event::Failed { error, .. } => panic!("{error}"),
            _ => None,
        });
        assert_eq!(taken.queue[0].id, "aaaaaaaaaaa");
        wait_for(&b, |e| {
            matches!(e, Event::PauseRequested { .. }).then_some(())
        });
    }

    /// The idle cost of two paired nodes with mDNS on (and the relay given in
    /// `MUSIC_TEST_IROH_RELAY`, if any): CPU time of this process over a minute.
    /// `cargo test -p music-core --release -- --ignored idle_cost --nocapture`.
    #[cfg(unix)]
    #[test]
    #[ignore]
    fn idle_cost() {
        fn cpu() -> Duration {
            // SAFETY: `getrusage` fills the struct it is given.
            let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
            unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
            let tv = |t: libc::timeval| {
                Duration::from_secs(t.tv_sec as u64) + Duration::from_micros(t.tv_usec as u64)
            };
            tv(usage.ru_utime) + tv(usage.ru_stime)
        }
        let relay = std::env::var("MUSIC_TEST_IROH_RELAY").ok();
        let (mut cfg_a, _) = config("A", Vec::new());
        let (mut cfg_b, _) = config("B", Vec::new());
        for cfg in [&mut cfg_a, &mut cfg_b] {
            cfg.local_discovery = true;
            cfg.relay_url = relay.clone();
        }
        let a = HandoffNode::start(cfg_a).unwrap();
        let b = HandoffNode::start(cfg_b).unwrap();
        a.set_paired(&[record(&b, "B")]);
        b.set_paired(&[record(&a, "A")]);
        // Sync and friends on as well (they add no timers: this checks it).
        for (node, name) in [(&a, "A"), (&b, "B")] {
            let lib = crate::library::Library::open_in_memory().unwrap();
            let engine = crate::sync::SyncEngine::open_in_memory(&node.id(), Some(lib)).unwrap();
            engine.set_categories(&crate::sync::Category::ALL);
            node.set_sync(Some(std::sync::Arc::new(engine)));
            let me = crate::friends::Identity::generate();
            let group = crate::friends::Group::create(&me, "G", name, &node.id(), now_unix_ms());
            node.set_friends(Some(FriendsSetup {
                identity: me,
                name: name.into(),
                groups: vec![group],
            }));
        }
        a.sync_with(&b.id());
        wait_for(&a, |e| matches!(e, Event::Synced { .. }).then_some(()));
        a.query(&b.id());
        wait_for(&a, |e| matches!(e, Event::Status { .. }).then_some(()));
        std::thread::sleep(Duration::from_secs(5));
        let (start, at) = (cpu(), Instant::now());
        std::thread::sleep(Duration::from_secs(60));
        let used = cpu() - start;
        eprintln!(
            "two idle nodes: {:.3} s CPU in {:.0} s ({:.3} % of one core, both together)",
            used.as_secs_f64(),
            at.elapsed().as_secs_f64(),
            100. * used.as_secs_f64() / at.elapsed().as_secs_f64()
        );
    }

    /// Friends on localhost: Ann makes a group and shows an invitation, Bob joins with
    /// the link; Ann's activity reaches Bob, a "listen together" too; a stranger is
    /// turned away; a wrong code doesn't join.
    #[test]
    fn friends_invite_activity_and_listen_together() {
        use crate::friends::{Activity, Group, Identity};
        let (ann_id, bob_id) = (Identity::generate(), Identity::generate());
        let (cfg_a, _) = config("Ann's Mac", Vec::new());
        let (cfg_b, _) = config("Bob's PC", Vec::new());
        let a = HandoffNode::start(cfg_a).unwrap();
        let b = HandoffNode::start(cfg_b).unwrap();
        let group = Group::create(&ann_id, "Friday", "Ann", &a.id(), now_unix_ms());
        a.set_friends(Some(FriendsSetup {
            identity: ann_id.clone(),
            name: "Ann".into(),
            groups: vec![group.clone()],
        }));
        b.set_friends(Some(FriendsSetup {
            identity: bob_id.clone(),
            name: "Bob".into(),
            groups: Vec::new(),
        }));
        assert!(a.start_invite("no-such-group").is_none());
        let offer = a.start_invite(group.id()).unwrap();
        let localhost = |link: &PairingLink| PairingLink {
            addrs: record(&a, "").addrs,
            ..link.clone()
        };
        // A wrong code first.
        let mut wrong = localhost(&offer.link);
        wrong.code = if offer.code == "AAAAAAAA" {
            "BBBBBBBB".into()
        } else {
            "AAAAAAAA".into()
        };
        b.join_group(PairInput::Link(wrong));
        let error = wait_for(&b, |e| match e {
            Event::JoinFailed(e) => Some(e),
            Event::Joined(_) => panic!("joined with a wrong code"),
            _ => None,
        });
        assert_eq!(error, PairError::WrongCode);
        // The link as shown (`music-friends://join?…`), then joined.
        let link = localhost(&offer.link).to_invite_link();
        b.join_group(PairInput::parse_invite(&link).unwrap());
        let joined = wait_for(&b, |e| match e {
            Event::Joined(g) => Some(g),
            Event::JoinFailed(e) => panic!("{e:?}"),
            _ => None,
        });
        assert!(joined.is_member(&bob_id.id()) && joined.is_member(&ann_id.id()));
        // The groups (with Bob), then the invitation ends (one batch, likely).
        let mut on_a = None;
        let name = wait_for(&a, |e| match e {
            Event::GroupsChanged(groups) => {
                on_a = Some(groups);
                None
            }
            Event::InviteEnded { joined } => Some(joined),
            _ => None,
        });
        assert_eq!(name.as_deref(), Some("Bob"));
        let on_a = on_a.expect("the groups changed on Ann's side");
        assert_eq!(on_a[0].member_of_device(&b.id()).unwrap().name, "Bob");
        // Both know where the other is (localhost here).
        let here = |node: &HandoffNode| (node.id(), None, record(node, "").addrs);
        a.set_friend_hints(&[here(&b)]);
        b.set_friend_hints(&[here(&a)]);

        // Ann plays something and shares it: Bob hears of it.
        let song = Activity {
            video_id: "aaaaaaaaaaa".into(),
            title: "Song".into(),
            artist: "Artist".into(),
            started_ms: 1,
            playing: true,
        };
        a.set_activity(Some(song.clone()));
        // The hello after joining may deliver the earlier (empty) activity first.
        let (member, activity) = wait_for(&b, |e| match e {
            Event::FriendActivity { member, activity }
                if member == ann_id.id() && activity.is_some() =>
            {
                Some((member, activity))
            }
            _ => None,
        });
        assert_eq!(member, ann_id.id());
        assert_eq!(activity, Some(song));
        // Private session: an empty activity goes out.
        a.set_activity(None);
        wait_for(&b, |e| match e {
            Event::FriendActivity {
                activity: None,
                member,
            } if member == ann_id.id() => Some(()),
            _ => None,
        });
        a.listen_together(group.id(), "music-together://session");
        let (from, link) = wait_for(&b, |e| match e {
            Event::ListenInvite { member, link, .. } => Some((member, link)),
            _ => None,
        });
        assert_eq!(
            (from.as_str(), link.as_str()),
            (ann_id.id().as_str(), "music-together://session")
        );

        // A stranger makes a group with the same id (owned by her) and vouches for Ann
        // in it, so her device says hello to Ann's: refused, nothing taken.
        let eve_id = Identity::generate();
        let (cfg_c, _) = config("Eve", Vec::new());
        let c = HandoffNode::start(cfg_c).unwrap();
        let mut fake = Group::create(&eve_id, "Friday", "Eve", &c.id(), now_unix_ms());
        fake.header.id = group.id().to_owned();
        fake.rename(&eve_id, "Friday", now_unix_ms()).unwrap();
        fake.vouch(&eve_id, &eve_id.id(), now_unix_ms()).unwrap();
        fake.set_self(&eve_id, "Eve", None, false, now_unix_ms());
        let mut ann_record = on_a[0].record(&ann_id.id()).unwrap().clone();
        ann_record.added_sig.clear();
        fake.members.push(ann_record);
        fake.vouch(&eve_id, &ann_id.id(), now_unix_ms()).unwrap();
        assert!(fake.is_member(&ann_id.id()));
        c.set_friends(Some(FriendsSetup {
            identity: eve_id.clone(),
            name: "Eve".into(),
            groups: vec![fake],
        }));
        c.set_friend_hints(&[here(&a)]);
        c.set_activity(Some(Activity {
            video_id: "eeeeeeeeeee".into(),
            ..Activity::default()
        }));
        std::thread::sleep(Duration::from_millis(3000));
        assert!(
            a.poll_events().iter().all(|e| !matches!(e,
                Event::FriendActivity { member, .. } if *member == eve_id.id())),
            "Ann took a stranger's hello"
        );
        assert!(
            c.poll_events()
                .iter()
                .all(|e| !matches!(e, Event::FriendActivity { .. } | Event::GroupsChanged(_))),
            "the stranger learnt something"
        );
    }

    /// Sync over the nodes (localhost): a like on A reaches B when B syncs; a device
    /// with sync off answers `sync_off`; B's newer change comes back to A unasked (A
    /// pulls back when B's request shows it knows more).
    #[test]
    fn sync_between_two_devices() {
        use std::sync::Arc;

        use crate::library::Library;
        use crate::sync::{Category, SyncEngine};
        let (cfg_a, _) = config("A", Vec::new());
        let (cfg_b, _) = config("B", Vec::new());
        let a = HandoffNode::start(cfg_a).unwrap();
        let b = HandoffNode::start(cfg_b).unwrap();
        a.set_paired(&[record(&b, "B")]);
        b.set_paired(&[record(&a, "A")]);
        let (la, lb) = (
            Library::open_in_memory().unwrap(),
            Library::open_in_memory().unwrap(),
        );
        let ea = Arc::new(SyncEngine::open_in_memory(&a.id(), Some(la.clone())).unwrap());
        let eb = Arc::new(SyncEngine::open_in_memory(&b.id(), Some(lb.clone())).unwrap());
        ea.set_categories(&Category::ALL);
        eb.set_categories(&Category::ALL);
        let song = |id: &str| crate::Track {
            video_id: id.into(),
            title: format!("Song {id}"),
            ..crate::Track::default()
        };
        la.like(&song("aaaaaaaaaaa")).unwrap();
        // A has sync off: B is refused.
        b.set_sync(Some(eb.clone()));
        b.sync_with(&a.id());
        let error = wait_for(&b, |e| match e {
            Event::SyncFailed { error, .. } => Some(error),
            Event::Synced { .. } => panic!("synced with sync off"),
            _ => None,
        });
        assert!(error.contains(messages::code::SYNC_OFF), "{error}");
        a.set_sync(Some(ea.clone()));
        b.sync_with(&a.id());
        let applied = wait_for(&b, |e| match e {
            Event::Synced { applied, .. } => Some(applied),
            Event::SyncFailed { error, .. } => panic!("{error}"),
            _ => None,
        });
        assert_eq!(applied.library, vec![Category::Likes]);
        assert!(lb.song("aaaaaaaaaaa").unwrap().unwrap().liked());
        // B likes something and pulls again: A, behind, pulls it back on its own.
        lb.like(&song("bbbbbbbbbbb")).unwrap();
        b.sync_with(&a.id());
        wait_for(&a, |e| match e {
            Event::Synced { applied, .. } if applied.received > 0 => Some(()),
            _ => None,
        });
        assert!(la.song("bbbbbbbbbbb").unwrap().unwrap().liked());
        assert!(ea.last_synced(&b.id()).is_some());
        // The change listener: a write on A notifies the node (debounced round).
        let notify = a.change_notifier();
        la.set_change_listener(Some(notify));
        la.like(&song("ccccccccccc")).unwrap();
        let liked = || {
            lb.song("ccccccccccc")
                .ok()
                .flatten()
                .is_some_and(|s| s.liked())
        };
        wait_for(&b, |e| {
            (matches!(e, Event::Synced { .. }) && liked()).then_some(())
        });
    }

    #[test]
    fn a_bad_relay_url_is_an_error() {
        let (mut cfg, _) = config("X", Vec::new());
        cfg.relay_url = Some("not a url".into());
        assert!(HandoffNode::start(cfg).is_err());
    }
}
