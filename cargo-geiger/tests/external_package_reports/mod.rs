use crate::context::Context;
use crate::integration_test::IntegrationTest;
use crate::report::{merge_test_reports, single_entry_safety_report, to_set};
use cargo_geiger_serde::{
    Count, CounterBlock, PackageId, PackageInfo, ReportEntry, SafetyReport,
    Source, UnsafeInfo,
};
use semver::Version;
use url::Url;

fn crates_io_source() -> Source {
    Source::Registry {
        name: "crates.io".into(),
        url: Url::parse("https://github.com/rust-lang/crates.io-index")
            .unwrap(),
    }
}

pub fn ref_slice_package_id() -> PackageId {
    PackageId {
        name: "ref_slice".into(),
        version: Version::new(1, 2, 1),
        source: crates_io_source(),
    }
}

pub fn ref_slice_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(ref_slice_package_id()),
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 4,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 10,
                    unsafe_: 2,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    single_entry_safety_report(entry)
}

pub fn either_package_id() -> PackageId {
    PackageId {
        name: "either".into(),
        version: Version::new(1, 19, 0),
        source: crates_io_source(),
    }
}

pub fn either_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(either_package_id()),
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 6,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 230,
                    unsafe_: 2,
                },
                item_impls: Count {
                    safe: 38,
                    unsafe_: 0,
                },
                item_traits: Count {
                    safe: 1,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 127,
                    unsafe_: 0,
                },
            },
            unused: CounterBlock {
                functions: Count {
                    safe: 4,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 27,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    single_entry_safety_report(entry)
}

pub fn doc_comment_package_id() -> PackageId {
    PackageId {
        name: "doc-comment".into(),
        version: Version::new(0, 3, 4),
        source: crates_io_source(),
    }
}

pub fn doc_comment_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(doc_comment_package_id()),
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 0,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 0,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    single_entry_safety_report(entry)
}

pub fn itertools_package_id() -> PackageId {
    PackageId {
        name: "itertools".into(),
        version: Version::new(0, 12, 1),
        source: Source::Git {
            url: Url::parse("https://github.com/rust-itertools/itertools.git")
                .unwrap(),
            rev: "98d3978".into(),
        },
    }
}

pub fn itertools_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo {
            dependencies: to_set(vec![either_package_id()]),
            ..PackageInfo::new(itertools_package_id())
        },
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 108,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 4202,
                    unsafe_: 13,
                },
                item_impls: Count {
                    safe: 233,
                    unsafe_: 0,
                },
                item_traits: Count {
                    safe: 17,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 337,
                    unsafe_: 0,
                },
            },
            unused: CounterBlock {
                functions: Count {
                    safe: 110,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 1720,
                    unsafe_: 70,
                },
                item_impls: Count {
                    safe: 30,
                    unsafe_: 3,
                },
                item_traits: Count {
                    safe: 2,
                    unsafe_: 1,
                },
                methods: Count {
                    safe: 35,
                    unsafe_: 3,
                },
            },
            ..Default::default()
        },
    };
    let mut report = single_entry_safety_report(entry);
    merge_test_reports(&mut report, either_safety_report());
    report
}

pub fn cfg_if_package_id() -> PackageId {
    PackageId {
        name: "cfg-if".into(),
        version: Version::new(1, 0, 5),
        source: crates_io_source(),
    }
}

pub fn cfg_if_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(cfg_if_package_id()),
        unsafety: Default::default(),
    };
    single_entry_safety_report(entry)
}

pub fn generational_arena_package_id() -> PackageId {
    PackageId {
        name: "generational-arena".into(),
        version: Version::new(0, 2, 9),
        source: crates_io_source(),
    }
}

pub fn generational_arena_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo {
            dependencies: to_set(vec![cfg_if_package_id()]),
            ..PackageInfo::new(generational_arena_package_id())
        },
        unsafety: UnsafeInfo {
            used: CounterBlock {
                exprs: Count {
                    safe: 446,
                    unsafe_: 0,
                },
                item_impls: Count {
                    safe: 26,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 51,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            unused: CounterBlock {
                functions: Count {
                    safe: 6,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 239,
                    unsafe_: 0,
                },
                item_impls: Count {
                    safe: 7,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 8,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            forbids_unsafe: true,
        },
    };
    let mut report = single_entry_safety_report(entry);
    merge_test_reports(&mut report, cfg_if_safety_report());
    report
}

pub fn idna_package_id() -> PackageId {
    PackageId {
        name: "idna".into(),
        version: Version::new(0, 1, 5),
        source: crates_io_source(),
    }
}

pub fn idna_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo {
            dependencies: to_set(vec![
                matches_package_id(),
                unicode_bidi_package_id(),
                unicode_normalization_package_id(),
            ]),
            ..PackageInfo::new(idna_package_id())
        },
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 17,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 13596,
                    unsafe_: 1,
                },
                ..Default::default()
            },
            unused: CounterBlock {
                functions: Count {
                    safe: 7,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 182,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let mut report = single_entry_safety_report(entry);
    merge_test_reports(&mut report, matches_safety_report());
    merge_test_reports(&mut report, unicode_bidi_safety_report());
    merge_test_reports(&mut report, unicode_normalization_safety_report());
    report
}

pub fn matches_package_id() -> PackageId {
    PackageId {
        name: "matches".into(),
        version: Version::new(0, 1, 10),
        source: crates_io_source(),
    }
}

pub fn matches_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(matches_package_id()),
        unsafety: Default::default(),
    };
    single_entry_safety_report(entry)
}

pub fn tinyvec_package_id() -> PackageId {
    PackageId {
        name: "tinyvec".into(),
        version: Version::new(1, 13, 3),
        source: crates_io_source(),
    }
}

pub fn tinyvec_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(tinyvec_package_id()),
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 2,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 2159,
                    unsafe_: 0,
                },
                item_impls: Count {
                    safe: 175,
                    unsafe_: 0,
                },
                item_traits: Count {
                    safe: 1,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 280,
                    unsafe_: 0,
                },
            },
            unused: CounterBlock {
                functions: Count {
                    safe: 30,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 371,
                    unsafe_: 0,
                },
                item_impls: Count {
                    safe: 3,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 7,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            forbids_unsafe: true,
            ..Default::default()
        },
    };
    single_entry_safety_report(entry)
}

pub fn unicode_bidi_package_id() -> PackageId {
    PackageId {
        name: "unicode-bidi".into(),
        version: Version::new(0, 3, 18),
        source: crates_io_source(),
    }
}

pub fn unicode_bidi_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo::new(unicode_bidi_package_id()),
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 34,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 3407,
                    unsafe_: 5,
                },
                item_impls: Count {
                    safe: 31,
                    unsafe_: 0,
                },
                item_traits: Count {
                    safe: 3,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 95,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let mut report = single_entry_safety_report(entry);
    merge_test_reports(&mut report, matches_safety_report());
    report
}

pub(super) fn unicode_normalization_package_id() -> PackageId {
    PackageId {
        name: "unicode-normalization".into(),
        version: Version::new(0, 1, 26),
        source: crates_io_source(),
    }
}

pub(super) fn unicode_normalization_safety_report() -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo {
            dependencies: to_set(vec![tinyvec_package_id()]),
            ..PackageInfo::new(unicode_normalization_package_id())
        },
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 45,
                    unsafe_: 1,
                },
                exprs: Count {
                    safe: 15618,
                    unsafe_: 24,
                },
                item_impls: Count {
                    safe: 19,
                    unsafe_: 0,
                },
                item_traits: Count {
                    safe: 1,
                    unsafe_: 0,
                },
                methods: Count {
                    safe: 37,
                    unsafe_: 0,
                },
            },
            unused: CounterBlock {
                functions: Count {
                    safe: 22,
                    unsafe_: 0,
                },
                exprs: Count {
                    safe: 84,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let mut report = single_entry_safety_report(entry);
    merge_test_reports(&mut report, tinyvec_safety_report());
    report
}

pub fn num_cpus_package_id(cx: &Context) -> PackageId {
    PackageId {
        name: "num_cpus".into(),
        version: Version::new(1, 10, 1),
        source: super::make_workspace_source(cx, "support", "num_cpus#1.10."),
    }
}

pub fn num_cpus_safety_report(cx: &Context) -> SafetyReport {
    let entry = ReportEntry {
        package: PackageInfo {
            dependencies: to_set(vec![make_package_id(cx, super::Test1::NAME)]),
            ..PackageInfo::new(num_cpus_package_id(cx))
        },
        unsafety: UnsafeInfo {
            used: CounterBlock {
                functions: Count {
                    safe: 1,
                    unsafe_: 0,
                },
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let mut report = single_entry_safety_report(entry);
    merge_test_reports(&mut report, super::Test1.expected_report(cx));
    report
}

pub fn make_package_id(cx: &Context, name: &str) -> PackageId {
    PackageId {
        name: name.into(),
        version: Version::new(0, 1, 0),
        source: make_source(cx, name),
    }
}

fn make_source(cx: &Context, name: &str) -> Source {
    Source::Path(
        Url::from_file_path(cx.crate_dir(&format!("{}#0.1.", name))).unwrap(),
    )
}
