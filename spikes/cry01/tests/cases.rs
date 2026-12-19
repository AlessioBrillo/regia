//! CRY-01 cases K-01..K-04, K-07..K-11 (K-05, K-06, K-12 are declared out of the reduced run), ten repetitions.
#![allow(clippy::unwrap_used)]

use std::time::Instant;

use regia_spike_cry01::{Device, Public, Relay, join_ok, join_tag, verification_code};

const RUNS: usize = 10;

fn family(names: &[&str]) -> (Vec<Device>, Relay) {
    let devices: Vec<Device> = names.iter().map(|n| Device::new(n)).collect();
    let mut relay = Relay::default();
    for d in &devices {
        relay.add(d.public());
    }
    (devices, relay)
}

fn send(from: &Device, relay: &mut Relay, body: &str) -> Vec<u8> {
    let sealed = from.seal(body, &relay.members()).unwrap();
    assert!(relay.push(&from.name, sealed.clone()), "member refused");
    sealed
}

#[test]
fn k01_k02_every_member_reads_and_a_stranger_does_not() {
    for _ in 0..RUNS {
        let (d, mut relay) = family(&["papa", "mamma"]);
        let members = relay.members();
        let sealed = send(&d[0], &mut relay, "CANARY-latte");
        assert_eq!(d[1].open(&sealed, &members).unwrap().1, "CANARY-latte");
        assert!(!contains(&sealed, b"CANARY"), "plaintext on the relay");
        let stranger = Device::new("estraneo");
        assert!(stranger.open(&sealed, &members).is_none());
        assert!(relay.pull("estraneo", 0).is_none());
        assert!(!relay.push("estraneo", sealed));
    }
}

#[test]
fn k02_an_unknown_author_or_a_forged_body_is_refused() {
    for _ in 0..RUNS {
        let (d, relay) = family(&["papa", "mamma"]);
        let members = relay.members();
        // Encrypted to the family by someone who is not a member.
        let forged = Device::new("papa").seal("pane", &members).unwrap();
        assert!(d[1].open(&forged, &members).is_none());
    }
}

#[test]
fn k03_k07_a_new_device_reads_later_data_and_needs_a_snapshot_for_earlier_data() {
    for _ in 0..RUNS {
        let (d, mut relay) = family(&["papa", "mamma"]);
        let before = send(&d[0], &mut relay, "prima");
        let tablet = Device::new("mamma-tablet");
        relay.add(tablet.public());
        let members = relay.members();
        assert!(
            tablet.open(&before, &members).is_none(),
            "history is not readable"
        );
        let snapshot = send(&d[0], &mut relay, "snapshot: prima");
        assert_eq!(
            tablet.open(&snapshot, &members).unwrap().1,
            "snapshot: prima"
        );
        let after = send(&d[0], &mut relay, "dopo");
        assert_eq!(tablet.open(&after, &members).unwrap().1, "dopo");
    }
}

#[test]
fn k04_k08_k11_a_removed_member_gets_nothing_new_and_is_refused_but_keeps_copies() {
    for _ in 0..RUNS {
        let (d, mut relay) = family(&["papa", "mamma", "figlio"]);
        let before = send(&d[0], &mut relay, "prima");
        let old_members = relay.members();
        // Offline edit prepared before the removal is known (K-08).
        let offline = d[2].seal("offline", &old_members).unwrap();
        // Removed by the admin or leaving on their own: the same operation (K-11).
        relay.remove("figlio");
        let after = send(&d[0], &mut relay, "dopo");
        assert!(d[2].open(&after, &old_members).is_none(), "future access");
        assert!(relay.pull("figlio", 0).is_none(), "relay access");
        assert!(!relay.push("figlio", offline), "offline edit accepted");
        // Stated limit: what was already received stays readable.
        assert_eq!(d[2].open(&before, &old_members).unwrap().1, "prima");
    }
}

#[test]
fn k09_k10_a_key_backup_reads_old_copies_only_and_a_lost_device_rejoins_from_a_snapshot() {
    for _ in 0..RUNS {
        let (d, mut relay) = family(&["papa", "mamma"]);
        let before = send(&d[0], &mut relay, "prima");
        let members = relay.members();
        let backup = d[1].export_secret();
        relay.remove("mamma");
        let after = send(&d[0], &mut relay, "dopo");
        let restored = Device::restore("mamma", &backup).unwrap();
        assert!(
            restored.open(&before, &members).is_some(),
            "old copy, declared"
        );
        assert!(restored.open(&after, &members).is_none(), "nothing new");
        // Total loss, no escrow: a new join plus the admin's snapshot.
        let phone = Device::new("mamma-2");
        relay.add(phone.public());
        let members: Vec<Public> = relay.members();
        let snapshot = send(&d[0], &mut relay, "snapshot: prima, dopo");
        assert!(phone.open(&snapshot, &members).is_some());
    }
}

#[test]
fn metrics_at_two_and_five_members() {
    let body = "x".repeat(600); // about one task envelope
    // Post-quantum operations are very slow without optimisation: fifty members only in the measured release run.
    let groups: &[usize] = if cfg!(debug_assertions) {
        &[2, 5]
    } else {
        &[2, 5, 50]
    };
    for &n in groups {
        let names: Vec<String> = (0..n).map(|i| format!("d{i}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (d, relay) = family(&names);
        let members = relay.members();
        let mut sizes = vec![];
        let start = Instant::now();
        for _ in 0..RUNS {
            sizes.push(d[0].seal(&body, &members).unwrap().len());
        }
        let seal = start.elapsed() / u32::try_from(RUNS).unwrap();
        let sealed = d[0].seal(&body, &members).unwrap();
        let start = Instant::now();
        for _ in 0..RUNS {
            assert!(d[n - 1].open(&sealed, &members).is_some());
        }
        let open = start.elapsed() / u32::try_from(RUNS).unwrap();
        sizes.sort_unstable();
        println!(
            "members={n} body=600B bytes={}..{} seal={seal:?} open={open:?}",
            sizes[0],
            sizes[RUNS - 1]
        );
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn k02_joining_needs_the_pairing_secret_and_a_matching_verification_code() {
    for _ in 0..RUNS {
        let newcomer = Device::new("figlio").public();
        let tag = join_tag(b"pairing-secret", &newcomer);
        assert!(join_ok(b"pairing-secret", &newcomer, &tag));
        assert!(
            !join_ok(b"guess", &newcomer, &tag),
            "relay without the secret"
        );
        let swapped = Device::new("figlio").public();
        assert!(!join_ok(b"pairing-secret", &swapped, &tag), "key swapped");
        // Someone holding the invite can authenticate their own keys; the code gives them away.
        let tag = join_tag(b"pairing-secret", &swapped);
        assert!(join_ok(b"pairing-secret", &swapped, &tag));
        assert_ne!(verification_code(&swapped), verification_code(&newcomer));
    }
}
