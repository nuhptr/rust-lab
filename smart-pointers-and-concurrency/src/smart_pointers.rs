use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/**
Alias tipe untuk simpul hub yang dimiliki bersama dalam satu thread dengan
kemampuan mutasi interior melalui `RefCell`.
*/
pub type SharedHubNode = Rc<RefCell<HubNode>>;

/**
Alias tipe untuk referensi lemah (*weak pointer*) menuju hub induk agar
tidak membentuk siklus referensi (*reference cycle*).
*/
pub type WeakHubNode = Weak<RefCell<HubNode>>;

/**
Struktur rantai rute pengiriman rekursif berbasis `Box` yang menghubungkan
beberapa hub transit hingga mencapai hub tujuan akhir.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteSegment {
    Destination {
        hub_name: String,
    },
    Hop {
        hub_name: String,
        distance_kilometers: u32,
        next_segment: Box<RouteSegment>,
    },
}

impl RouteSegment {
    /**
    Membuat simpul akhir rute pada hub tujuan pengiriman.
    */
    pub fn destination(hub_name: impl Into<String>) -> Self {
        Self::Destination {
            hub_name: hub_name.into(),
        }
    }

    /**
    Menambahkan segmen transit baru di depan rute yang sudah ada menggunakan `Box`.
    */
    pub fn prepend_hop(self, hub_name: impl Into<String>, distance_kilometers: u32) -> Self {
        Self::Hop {
            hub_name: hub_name.into(),
            distance_kilometers,
            next_segment: Box::new(self),
        }
    }

    /**
    Menghitung total jarak tempuh seluruh rantai rute secara rekursif dalam kilometer.
    */
    pub fn total_distance_kilometers(&self) -> u32 {
        match self {
            Self::Destination { .. } => 0,
            Self::Hop {
                distance_kilometers,
                next_segment,
                ..
            } => distance_kilometers + next_segment.total_distance_kilometers(),
        }
    }

    /**
    Mengumpulkan urutan nama seluruh hub dari titik awal hingga tujuan akhir.
    */
    pub fn hop_names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        let mut current_segment = self;

        loop {
            match current_segment {
                Self::Destination { hub_name } => {
                    names.push(hub_name.as_str());
                    break;
                }
                Self::Hop {
                    hub_name,
                    next_segment,
                    ..
                } => {
                    names.push(hub_name.as_str());
                    current_segment = next_segment;
                }
            }
        }

        names
    }
}

/**
Penghitung pemindaian lokal berbasis `Cell<u32>` yang dapat dinaikkan nilainya
melalui referensi baca-saja `&self` tanpa overhead borrow checking runtime.
*/
#[derive(Debug, Default)]
pub struct LocalScanCounter {
    scan_count: Cell<u32>,
}

impl LocalScanCounter {
    /**
    Membuat penghitung pemindaian baru dengan nilai awal nol.
    */
    pub fn new() -> Self {
        Self {
            scan_count: Cell::new(0),
        }
    }

    /**
    Menambah jumlah pemindaian sebanyak satu melalui interior mutability `Cell`.
    */
    pub fn record_scan(&self) {
        let updated_count = self.scan_count.get() + 1;
        self.scan_count.set(updated_count);
    }

    /**
    Membaca jumlah pemindaian terkini.
    */
    pub fn current_count(&self) -> u32 {
        self.scan_count.get()
    }
}

/**
Simpul hierarki hub logistik CXB Parcels yang memakai `Rc<RefCell<...>>` untuk
daftar cabang anak dan `Weak<RefCell<...>>` untuk tautan balik ke hub induk.
*/
#[derive(Debug)]
pub struct HubNode {
    pub hub_name: String,
    parent_hub: WeakHubNode,
    child_hubs: Vec<SharedHubNode>,
}

impl HubNode {
    /**
    Membuat simpul hub baru yang dibungkus dalam `Rc<RefCell<HubNode>>`.
    */
    pub fn new(hub_name: impl Into<String>) -> SharedHubNode {
        Rc::new(RefCell::new(Self {
            hub_name: hub_name.into(),
            parent_hub: Weak::new(),
            child_hubs: Vec::new(),
        }))
    }

    /**
    Menghubungkan hub cabang ke hub induk dengan referensi kuat ke bawah (`Rc`)
    dan referensi lemah ke atas (`Weak`) agar bebas kebocoran memori.
    */
    pub fn attach_child(parent_hub: &SharedHubNode, child_hub: &SharedHubNode) {
        child_hub.borrow_mut().parent_hub = Rc::downgrade(parent_hub);
        parent_hub
            .borrow_mut()
            .child_hubs
            .push(Rc::clone(child_hub));
    }

    /**
    Mengambil nama hub induk apabila hub induk masih hidup di memori.
    */
    pub fn parent_name(hub_node: &SharedHubNode) -> Option<String> {
        hub_node
            .borrow()
            .parent_hub
            .upgrade()
            .map(|parent_reference| parent_reference.borrow().hub_name.clone())
    }

    /**
    Mengembalikan jumlah hub cabang langsung yang terhubung ke simpul ini.
    */
    pub fn child_count(&self) -> usize {
        self.child_hubs.len()
    }
}

/**
Mendemonstrasikan penggunaan `Box` rekursif, `Cell`, serta hierarki bebas siklus
`Rc<RefCell<HubNode>>` + `Weak` pada jaringan hub CXB Parcels.
*/
pub fn run_demo() {
    let route = RouteSegment::destination("Hub-Surabaya")
        .prepend_hop("Hub-Semarang", 350)
        .prepend_hop("Hub-Jakarta", 440);

    println!(
        "Rute pengiriman: {} (total {} km)",
        route.hop_names().join(" -> "),
        route.total_distance_kilometers()
    );

    let scan_counter = LocalScanCounter::new();
    scan_counter.record_scan();
    scan_counter.record_scan();
    println!(
        "Total pindaian lokal (Cell): {}",
        scan_counter.current_count()
    );

    let central_hub = HubNode::new("Regional-Jawa");
    let bandung_branch = HubNode::new("Cabang-Bandung");
    HubNode::attach_child(&central_hub, &bandung_branch);

    println!(
        "Hub '{}' memiliki {} cabang; induk '{}' adalah {:?}",
        central_hub.borrow().hub_name,
        central_hub.borrow().child_count(),
        bandung_branch.borrow().hub_name,
        HubNode::parent_name(&bandung_branch)
    );
    println!(
        "Reference count Regional-Jawa -> strong: {}, weak: {}",
        Rc::strong_count(&central_hub),
        Rc::weak_count(&central_hub)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_recursive_box_route_distance_and_hops() {
        let route = RouteSegment::destination("Denpasar")
            .prepend_hop("Surabaya", 415)
            .prepend_hop("Jakarta", 780);

        assert_eq!(route.total_distance_kilometers(), 1_195);
        assert_eq!(route.hop_names(), vec!["Jakarta", "Surabaya", "Denpasar"]);
    }

    #[test]
    fn mutates_scan_counter_through_shared_reference_with_cell() {
        let counter = LocalScanCounter::new();

        counter.record_scan();
        counter.record_scan();
        counter.record_scan();

        assert_eq!(counter.current_count(), 3);
    }

    #[test]
    fn drops_parent_cleanly_without_reference_cycle_using_weak() {
        let branch_hub = HubNode::new("Cabang-Bogor");

        {
            let regional_hub = HubNode::new("Regional-Jabodetabek");
            HubNode::attach_child(&regional_hub, &branch_hub);

            assert_eq!(Rc::strong_count(&regional_hub), 1);
            assert_eq!(Rc::weak_count(&regional_hub), 1);
            assert_eq!(
                HubNode::parent_name(&branch_hub),
                Some(String::from("Regional-Jabodetabek"))
            );
        }

        assert_eq!(HubNode::parent_name(&branch_hub), None);
    }
}
