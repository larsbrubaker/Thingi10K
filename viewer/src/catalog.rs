use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize)]
pub struct Model {
    pub id: u32,
    pub thing_id: u32,
    pub name: String,
    pub license: String,
    pub vertices: u32,
    pub faces: u32,
    pub closed: bool,
    pub edge_manifold: bool,
    pub vertex_manifold: bool,
    pub single_component: bool,
    pub pwn: bool,
    pub degenerate_faces: bool,
    pub duplicated_faces: bool,
    pub weld_result: Option<String>,
    pub format: String,
    pub repo: u8,
    pub parts: Option<u8>,
    #[serde(skip)]
    search: String,
}

pub const FILTERS: [&str; 5] = [
    "Closed",
    "Edge manifold",
    "Vertex manifold",
    "Single part",
    "PWN",
];
impl Model {
    pub fn flags(&self) -> [bool; 5] {
        [
            self.closed,
            self.edge_manifold,
            self.vertex_manifold,
            self.single_component,
            self.pwn,
        ]
    }
    pub fn file(&self) -> String {
        format!("{}.{}", self.id, self.format)
    }

    pub fn archives(&self) -> Vec<String> {
        let file = self.file();
        match self.parts {
            Some(n) => (1..=n).map(|i| format!("{file}_{i}.zip")).collect(),
            None => vec![format!("{file}.zip")],
        }
    }

    pub fn url(&self, base: &str, archive: &str) -> String {
        format!(
            "{}/Thingi10K-meshes-{}@main/meshes/{archive}",
            base.trim_end_matches('/'),
            self.repo
        )
    }
}

#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Query {
    pub text: String,
    pub flags: [Option<bool>; 5],
    pub sort: usize,
    pub descending: bool,
    pub min_faces: u32,
    pub max_faces: Option<u32>,
}

pub fn models() -> Vec<Model> {
    let mut models: Vec<Model> = serde_json::from_str(include_str!("../../docs/data/models.json"))
        .expect("valid embedded Thingi10K catalog");
    for m in &mut models {
        m.search = format!("{} {} {}", m.name.to_lowercase(), m.id, m.thing_id);
    }
    models
}

impl Query {
    pub fn results(&self, models: &[Model]) -> Vec<usize> {
        let term = self.text.trim().to_lowercase();
        let mut matches: Vec<_> = models
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                m.faces >= self.min_faces
                    && m.faces <= self.max_faces.unwrap_or(u32::MAX)
                    && m.search.contains(&term)
                    && self
                        .flags
                        .iter()
                        .zip(m.flags())
                        .all(|(filter, flag)| filter.is_none_or(|v| v == flag))
            })
            .map(|(i, _)| i)
            .collect();
        if self.sort == 2 {
            matches.sort_by_cached_key(|&i| models[i].name.to_lowercase());
        } else {
            matches.sort_by_key(|&i| match self.sort {
                1 => models[i].thing_id,
                3 => models[i].faces,
                _ => models[i].id,
            });
        }
        if self.descending {
            matches.reverse();
        }
        matches
    }
}

#[test]
fn catalog_filters_and_parts() {
    let all = models();
    let mut q = Query::default();
    assert_eq!(q.results(&all).len(), 9997);
    q.text = "OcToCaT".into();
    assert!(q.results(&all).iter().any(|&i| all[i].id == 32770));
    q.text = "10367".into();
    q.min_faces = 37884;
    q.max_faces = Some(37884);
    assert!(q.results(&all).iter().any(|&i| all[i].id == 32770));
    q.flags[0] = Some(false);
    assert!(!q.results(&all).iter().any(|&i| all[i].id == 32770));
    let moon = all.iter().find(|m| m.id == 45811).unwrap();
    assert_eq!(
        moon.archives(),
        [
            "45811.stl_1.zip",
            "45811.stl_2.zip",
            "45811.stl_3.zip",
            "45811.stl_4.zip"
        ]
    );
}
