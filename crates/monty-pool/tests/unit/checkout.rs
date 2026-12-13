use std::time::Duration;

use monty_types::{
    CreateExclusiveCallArgs, FileMode, GetenvArgs, ImportArgs, MkdirCallArgs, MontyObject, MontyPath, OpenCallArgs,
    OsFunctionCall, PathBytesDataArgs, PathStringDataArgs, RenameCallArgs, ScanArgs, TimeCaller, TypeHintsTarget,
    UrandomArgs,
};

use super::{MountAccess, classify_mount_access};

fn path(p: &str) -> MontyPath {
    MontyPath::new(p.to_owned())
}

#[test]
fn classify_mount_access_covers_reads_writes_and_non_fs() {
    let reads = [
        OsFunctionCall::Exists(path("/mnt/a")),
        OsFunctionCall::IsFile(path("/mnt/a")),
        OsFunctionCall::IsDir(path("/mnt/a")),
        OsFunctionCall::IsSymlink(path("/mnt/a")),
        OsFunctionCall::ReadText(path("/mnt/a")),
        OsFunctionCall::ReadBytes(path("/mnt/a")),
        OsFunctionCall::Stat(path("/mnt/a")),
        OsFunctionCall::Iterdir(path("/mnt")),
        OsFunctionCall::Scan(ScanArgs::listing(path("/mnt"), Some(1), false)),
        OsFunctionCall::Resolve(path("/mnt/a")),
        OsFunctionCall::Absolute(path("/mnt/a")),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::Read(false),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::Read(true),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::ReadUpdate(false),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::ReadUpdate(true),
        }),
    ];
    for call in &reads {
        assert_eq!(
            classify_mount_access(call),
            Some(MountAccess::Read),
            "expected Read for {call:?}"
        );
    }

    let zero_byte_writes = [
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::Write(false),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::Write(true),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::WriteUpdate(false),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::WriteUpdate(true),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::Append(false),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::Append(true),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::AppendUpdate(false),
        }),
        OsFunctionCall::Open(OpenCallArgs {
            path: path("/mnt/a"),
            mode: FileMode::AppendUpdate(true),
        }),
        OsFunctionCall::CreateExclusive(CreateExclusiveCallArgs {
            path: path("/mnt/new"),
            mode: FileMode::Write(false),
            permissions: 0o600,
        }),
        OsFunctionCall::Mkdir(MkdirCallArgs {
            path: path("/mnt/dir"),
            parents: true,
            exist_ok: false,
        }),
        OsFunctionCall::Unlink(path("/mnt/a")),
        OsFunctionCall::Rmdir(path("/mnt/dir")),
        OsFunctionCall::Rename(RenameCallArgs {
            src: path("/mnt/a"),
            dst: path("/mnt/b"),
        }),
        OsFunctionCall::WriteText(PathStringDataArgs {
            path: path("/mnt/a"),
            data: String::new(),
        }),
        OsFunctionCall::AppendText(PathStringDataArgs {
            path: path("/mnt/a"),
            data: String::new(),
        }),
        OsFunctionCall::WriteBytes(PathBytesDataArgs {
            path: path("/mnt/a"),
            data: Vec::new(),
        }),
        OsFunctionCall::AppendBytes(PathBytesDataArgs {
            path: path("/mnt/a"),
            data: Vec::new(),
        }),
    ];
    for call in &zero_byte_writes {
        assert_eq!(
            classify_mount_access(call),
            Some(MountAccess::Write { bytes: 0 }),
            "expected zero-byte Write for {call:?}"
        );
    }

    // Multibyte UTF-8 text counts UTF-8 bytes, not char count.
    assert_eq!(
        classify_mount_access(&OsFunctionCall::WriteText(PathStringDataArgs {
            path: path("/mnt/a"),
            data: "héllo🦀".to_owned(),
        })),
        Some(MountAccess::Write { bytes: 10 })
    );
    assert_eq!(
        classify_mount_access(&OsFunctionCall::AppendText(PathStringDataArgs {
            path: path("/mnt/a"),
            data: "日本語".to_owned(),
        })),
        Some(MountAccess::Write { bytes: 9 })
    );
    assert_eq!(
        classify_mount_access(&OsFunctionCall::WriteBytes(PathBytesDataArgs {
            path: path("/mnt/a"),
            data: vec![0x00, 0x01, 0xff, 0x2a],
        })),
        Some(MountAccess::Write { bytes: 4 })
    );
    assert_eq!(
        classify_mount_access(&OsFunctionCall::AppendBytes(PathBytesDataArgs {
            path: path("/mnt/a"),
            data: vec![0xde, 0xad, 0xbe],
        })),
        Some(MountAccess::Write { bytes: 3 })
    );

    let non_fs = [
        OsFunctionCall::Getenv(GetenvArgs {
            key: "KEY".to_owned(),
            default: MontyObject::none(),
        }),
        OsFunctionCall::GetEnviron,
        OsFunctionCall::DateToday,
        OsFunctionCall::DateTimeNow(None),
        OsFunctionCall::Urandom(UrandomArgs { size: 16 }),
        OsFunctionCall::Time(TimeCaller::Time),
        OsFunctionCall::Sleep(Duration::from_millis(1)),
        OsFunctionCall::SystemSleep(Duration::from_millis(1)),
        OsFunctionCall::AsyncSleep(Duration::from_millis(1)),
        OsFunctionCall::AsyncSystemSleep(Duration::from_millis(1)),
        OsFunctionCall::Import(ImportArgs::new("mod")),
        OsFunctionCall::ImportStubs(vec!["mod".to_owned()]),
        OsFunctionCall::GetTypeHints(TypeHintsTarget::Function("f".to_owned())),
    ];
    for call in &non_fs {
        assert_eq!(classify_mount_access(call), None, "expected None for {call:?}");
    }
}
