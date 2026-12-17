use std::sync::mpsc;
use std::thread;

/**
Event hasil pemindaian satu paket yang dikirim dari thread jalur pemindai
(*scanner lane*) menuju agregator pusat melalui kanal `mpsc`.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedParcelEvent {
    pub scanner_lane: String,
    pub tracking_code: String,
    pub weight_grams: u32,
}

/**
Menjalankan pipeline pemindaian paket secara paralel menggunakan satu OS thread
per jalur pemindai dan menyatukan seluruh hasilnya melalui kanal `mpsc`.
*/
pub fn run_parallel_scanner_pipeline(
    lane_batches: Vec<(String, Vec<(String, u32)>)>,
) -> Vec<ScannedParcelEvent> {
    let (sender, receiver) = mpsc::channel::<ScannedParcelEvent>();
    let mut worker_handles = Vec::with_capacity(lane_batches.len());

    for (scanner_lane, parcel_items) in lane_batches {
        let lane_sender = sender.clone();

        let worker_handle = thread::spawn(move || {
            for (tracking_code, weight_grams) in parcel_items {
                let scan_event = ScannedParcelEvent {
                    scanner_lane: scanner_lane.clone(),
                    tracking_code,
                    weight_grams,
                };

                if lane_sender.send(scan_event).is_err() {
                    break;
                }
            }
        });

        worker_handles.push(worker_handle);
    }

    drop(sender);

    let mut collected_events: Vec<ScannedParcelEvent> = receiver.into_iter().collect();

    for worker_handle in worker_handles {
        worker_handle
            .join()
            .expect("thread pemindai tidak boleh panic");
    }

    collected_events.sort_by(|left_event, right_event| {
        left_event
            .tracking_code
            .cmp(&right_event.tracking_code)
            .then_with(|| left_event.scanner_lane.cmp(&right_event.scanner_lane))
    });

    collected_events
}

/**
Mendemonstrasikan pemrosesan paralel dua jalur pemindai konveyor CXB Parcels
menggunakan `std::thread::spawn` dan `std::sync::mpsc::channel`.
*/
pub fn run_demo() {
    let lane_batches = vec![
        (
            String::from("Lane-A"),
            vec![
                (String::from("CXB-701"), 900),
                (String::from("CXB-703"), 1_450),
            ],
        ),
        (
            String::from("Lane-B"),
            vec![
                (String::from("CXB-702"), 2_100),
                (String::from("CXB-704"), 650),
            ],
        ),
    ];

    let scanned_events = run_parallel_scanner_pipeline(lane_batches);

    println!(
        "Agregator menerima {} event pemindaian dari jalur paralel:",
        scanned_events.len()
    );

    for event in scanned_events {
        println!(
            "  [{}] Resi {} ({}g)",
            event.scanner_lane, event.tracking_code, event.weight_grams
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_all_events_from_multiple_scanner_threads() {
        let lane_batches = vec![
            (
                String::from("Lane-Utara"),
                vec![
                    (String::from("CXB-003"), 1_200),
                    (String::from("CXB-001"), 500),
                ],
            ),
            (
                String::from("Lane-Selatan"),
                vec![(String::from("CXB-002"), 850)],
            ),
        ];

        let events = run_parallel_scanner_pipeline(lane_batches);

        assert_eq!(events.len(), 3);
        assert_eq!(events[0].tracking_code, "CXB-001");
        assert_eq!(events[1].tracking_code, "CXB-002");
        assert_eq!(events[2].tracking_code, "CXB-003");
    }

    #[test]
    fn handles_empty_lane_batches_cleanly() {
        let events = run_parallel_scanner_pipeline(Vec::new());

        assert!(events.is_empty());
    }
}
