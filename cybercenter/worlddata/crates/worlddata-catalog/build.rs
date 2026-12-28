use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct DomainsFile {
    domains: Vec<DomainRow>,
}
#[derive(Deserialize)]
struct DomainRow {
    id: String,
    label: String,
    short: String,
    order: u16,
    description: String,
}

#[derive(Deserialize)]
struct TopicsFile {
    topics: Vec<TopicRow>,
}
#[derive(Deserialize)]
struct TopicRow {
    id: String,
    rust_ident: String,
    label: String,
    domain: String,
    order: u16,
}

#[derive(Deserialize)]
struct CollectionsFile {
    collections: Vec<CollectionRow>,
}
#[derive(Deserialize)]
struct CollectionRow {
    id: String,
    rust_ident: String,
    label: String,
    parents: Vec<String>,
    lead: String,
    order: u16,
    aliases: String,
}

#[derive(Deserialize)]
struct ProvidersFile {
    providers: Vec<ProviderRow>,
}
#[derive(Deserialize)]
struct ProviderRow {
    id: String,
    name: String,
    url: String,
    license: String,
    attribution: String,
    commercial_ok: bool,
    commercial_tier: String,
    commercial_note: String,
}

#[derive(Deserialize)]
struct ChannelsFile {
    #[serde(default)]
    channels: Vec<ChannelRow>,
}
#[derive(Deserialize)]
struct ChannelRow {
    key: String,
    rust_ident: String,
    title: String,
    short: String,
    domain: String,
    collections: Vec<String>,
    source: String,
    tier: String,
    rank: u16,
    cadence: String,
    mapped: bool,
    requires_key: bool,
    provider: String,
    #[serde(default)]
    commercial_provider: Option<String>,
    aliases: String,
    description: String,
    #[serde(default)]
    measurement_note: String,
    #[serde(default)]
    reference_period: String,
    #[serde(default)]
    source_edition: String,
    #[serde(default)]
    atlas_ids: Vec<String>,
}

#[derive(Deserialize)]
struct ReadinessFile {
    #[serde(default)]
    families: Vec<ReadinessRow>,
}
#[derive(Deserialize)]
struct ReadinessRow {
    id: String,
    #[serde(default)]
    channel: Option<String>,
    provider: String,
    status: String,
    commercial_ok: bool,
}

fn read_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> T {
    println!("cargo:rerun-if-changed={}", path.display());
    let raw = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    toml::from_str(&raw).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

fn source_enum(s: &str) -> &'static str {
    match s {
        "feed" => "SourceKind::Feed",
        "hybrid" => "SourceKind::Hybrid",
        "local" => "SourceKind::Local",
        "archive" => "SourceKind::Archive",
        "visual" => "SourceKind::Visual",
        "reference" => "SourceKind::Reference",
        other => panic!("unknown source kind: {other}"),
    }
}

fn tier_enum(s: &str) -> &'static str {
    match s {
        "flagship" => "Tier::Flagship",
        "standard" => "Tier::Standard",
        "archive_deep" => "Tier::ArchiveDeep",
        "utility" => "Tier::Utility",
        other => panic!("unknown tier: {other}"),
    }
}

fn cadence_enum(s: &str) -> &'static str {
    match s {
        "realtime" => "Cadence::Realtime",
        "hourly" => "Cadence::Hourly",
        "daily" => "Cadence::Daily",
        "periodic" => "Cadence::Periodic",
        "static_archive" => "Cadence::StaticArchive",
        "local_live" => "Cadence::LocalLive",
        other => panic!("unknown cadence: {other}"),
    }
}

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../manifest");
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("channels").display()
    );

    let mut domains: Vec<DomainRow> =
        read_toml::<DomainsFile>(&manifest_dir.join("domains.toml")).domains;
    domains.sort_by_key(|d| d.order);
    let mut topics: Vec<TopicRow> =
        read_toml::<TopicsFile>(&manifest_dir.join("topics.toml")).topics;
    topics.sort_by_key(|t| t.order);
    let mut collections: Vec<CollectionRow> =
        read_toml::<CollectionsFile>(&manifest_dir.join("collections.toml")).collections;
    collections.sort_by_key(|c| c.order);
    let mut providers: Vec<ProviderRow> =
        read_toml::<ProvidersFile>(&manifest_dir.join("providers.toml")).providers;
    providers.sort_by(|a, b| a.id.cmp(&b.id));
    let readiness_path = manifest_dir.join("atlas").join("readiness.toml");
    let readiness_families = read_toml::<ReadinessFile>(&readiness_path).families;

    let mut chan_files: Vec<PathBuf> = fs::read_dir(manifest_dir.join("channels"))
        .expect("manifest/channels dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "toml"))
        .collect();
    chan_files.sort();
    let mut channels = Vec::new();
    for path in chan_files {
        channels.extend(read_toml::<ChannelsFile>(&path).channels);
    }

    let domain_idx: BTreeMap<&str, usize> = domains
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.as_str(), i))
        .collect();
    let topic_idx: BTreeMap<&str, usize> = topics
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.as_str(), i))
        .collect();
    let coll_idx: BTreeMap<&str, usize> = collections
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();
    let prov_idx: BTreeMap<&str, usize> = providers
        .iter()
        .enumerate()
        .map(|(i, p)| (p.id.as_str(), i))
        .collect();

    let mut seen_keys = HashSet::new();
    for c in &channels {
        assert!(
            seen_keys.insert(c.key.as_str()),
            "duplicate channel key {}",
            c.key
        );
        assert!(
            domain_idx.contains_key(c.domain.as_str()),
            "unknown domain {}",
            c.domain
        );
        assert!(
            prov_idx.contains_key(c.provider.as_str()),
            "unknown provider {}",
            c.provider
        );
        if let Some(cp) = &c.commercial_provider {
            let idx = *prov_idx
                .get(cp.as_str())
                .unwrap_or_else(|| panic!("unknown commercial_provider {cp}"));
            assert!(
                providers[idx].commercial_ok,
                "commercial_provider {cp} on {} must have commercial_ok=true",
                c.key
            );
        }
        for col in &c.collections {
            assert!(
                coll_idx.contains_key(col.as_str()),
                "unknown collection {col}"
            );
        }
    }

    for c in &collections {
        assert!(
            seen_keys.contains(c.lead.as_str()),
            "collection {} references unknown lead channel {}",
            c.id,
            c.lead
        );
    }

    assert!(
        !readiness_families.is_empty(),
        "manifest/atlas/readiness.toml must define at least one readiness family"
    );

    let mut readiness_comm_ok: BTreeMap<&str, bool> = BTreeMap::new();
    for fam in &readiness_families {
        match fam.status.as_str() {
            "implemented" => {
                let Some(ch) = fam.channel.as_deref() else {
                    panic!("implemented readiness family {} missing channel", fam.id);
                };
                assert!(
                    seen_keys.contains(ch),
                    "implemented readiness family {} references unknown channel {}",
                    fam.id,
                    ch
                );
                let prov_ok = prov_idx
                    .get(fam.provider.as_str())
                    .is_some_and(|&idx| providers[idx].commercial_ok);
                let fam_ok = fam.commercial_ok && prov_ok;
                let entry = readiness_comm_ok.entry(ch).or_insert(true);
                if !fam_ok {
                    *entry = false;
                }
            }
            "queued" | "blocked" => {}
            other => panic!("readiness family {} has invalid status {other:?}", fam.id),
        }
    }

    let mut out = String::from("// Auto-generated from worlddata/manifest/*.toml by build.rs.\n");
    out.push_str("pub const DOMAINS: &[DomainMeta] = &[\n");
    for d in &domains {
        out.push_str(&format!(
            "    DomainMeta {{ id: {:?}, label: {:?}, short: {:?}, order: {}, description: {:?} }},\n",
            d.id, d.label, d.short, d.order, d.description
        ));
    }
    out.push_str("];\n\npub const TOPICS: &[TopicMeta] = &[\n");
    for t in &topics {
        let di = domain_idx[t.domain.as_str()];
        out.push_str(&format!(
            "    TopicMeta {{ id: {:?}, rust_ident: {:?}, label: {:?}, domain: {:?}, domain_index: {}, order: {} }},\n",
            t.id, t.rust_ident, t.label, t.domain, di, t.order
        ));
    }
    out.push_str("];\n\npub const COLLECTIONS: &[CollectionMeta] = &[\n");
    for c in &collections {
        let parents: Vec<String> = c
            .parents
            .iter()
            .map(|p| {
                assert!(
                    topic_idx.contains_key(p.as_str()),
                    "unknown parent topic {p}"
                );
                format!("{:?}", p)
            })
            .collect();
        out.push_str(&format!(
            "    CollectionMeta {{ id: {:?}, rust_ident: {:?}, label: {:?}, parents: &[{}], lead: {:?}, order: {}, aliases: {:?} }},\n",
            c.id, c.rust_ident, c.label, parents.join(", "), c.lead, c.order, c.aliases
        ));
    }
    out.push_str("];\n\npub const PROVIDERS: &[ProviderMeta] = &[\n");
    for p in &providers {
        out.push_str(&format!(
            "    ProviderMeta {{ id: {:?}, name: {:?}, url: {:?}, license: {:?}, attribution: {:?}, commercial_ok: {}, commercial_tier: {:?}, commercial_note: {:?} }},\n",
            p.id, p.name, p.url, p.license, p.attribution, p.commercial_ok, p.commercial_tier, p.commercial_note
        ));
    }
    out.push_str("];\n\npub const CHANNELS: &[ChannelMeta] = &[\n");
    for c in &channels {
        let di = domain_idx[c.domain.as_str()];
        let pi = prov_idx[c.provider.as_str()];
        let cpi = c.commercial_provider.as_deref().map(|cp| prov_idx[cp]);
        let colls: Vec<String> = c.collections.iter().map(|x| format!("{:?}", x)).collect();
        let atlas_ids: Vec<String> = c.atlas_ids.iter().map(|x| format!("{:?}", x)).collect();
        let r_ok = readiness_comm_ok.get(c.key.as_str()) != Some(&false);
        out.push_str(&format!(
            "    ChannelMeta {{ key: {:?}, rust_ident: {:?}, title: {:?}, short: {:?}, domain: {:?}, domain_index: {}, collections: &[{}], source: {}, tier: {}, rank: {}, cadence: {}, mapped: {}, requires_key: {}, provider: {:?}, provider_index: {}, commercial_provider: {:?}, commercial_provider_index: {:?}, aliases: {:?}, description: {:?}, measurement_note: {:?}, reference_period: {:?}, source_edition: {:?}, atlas_ids: &[{}], readiness_commercial_ok: {} }},\n",
            c.key,
            c.rust_ident,
            c.title,
            c.short,
            c.domain,
            di,
            colls.join(", "),
            source_enum(&c.source),
            tier_enum(&c.tier),
            c.rank,
            cadence_enum(&c.cadence),
            c.mapped,
            c.requires_key,
            c.provider,
            pi,
            c.commercial_provider.as_deref(),
            cpi,
            c.aliases,
            c.description,
            c.measurement_note,
            c.reference_period,
            c.source_edition,
            atlas_ids.join(", "),
            r_ok
        ));
    }
    out.push_str("];\n");

    let dest = PathBuf::from(env::var("OUT_DIR").unwrap()).join("registry.rs");
    fs::write(dest, out).expect("write generated registry.rs");
}
