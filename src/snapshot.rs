use std::time::Duration;

pub struct Snapshot {
    pub cwnd_bytes: u64,
    pub bytes_in_flight: u64,
    pub pacing_rate_bps: u64,
    pub min_rtt: Duration,
    //smoothed RTT
    pub srrtt: Duration,
    pub rtt_variance: Duration,
    pub loss: LossStats,
}

#[derive(Debug, Clone)]
pub struct LossStats {
    //Packets lost over total packets sent
    pub total_packets: u64,

    //Packets lost in the last interval
    pub lost_packets: u64,

    //Loss rate as a float between 0.0 and 1.0
    pub loss_rate: f32,
}
impl LossStats {
    pub fn new(total_packets: u64, lost_packets: u64) -> Self {
        let loss_rate = if total_packets == 0 {
            0.0
        } else {
            lost_packets as f32 / total_packets as f32
        };

        LossStats {
            total_packets,
            lost_packets,
            loss_rate,
        }
    }
}

impl Snapshot {
    pub fn new(
        cwnd_bytes: u64,
        bytes_in_flight: u64,
        pacing_rate_bps: u64,
        min_rtt: Duration,
        srrtt: Duration,
        rtt_variance: Duration,
        loss: LossStats,
    ) -> Self {
        Snapshot {
            cwnd_bytes,
            bytes_in_flight,
            pacing_rate_bps,
            min_rtt,
            srrtt,
            rtt_variance,
            loss,
        }
    }
}

impl Default for Snapshot {
    fn default() -> Self {
        Snapshot {
            cwnd_bytes: 0,
            bytes_in_flight: 0,
            pacing_rate_bps: 0,
            min_rtt: Duration::from_millis(0),
            srrtt: Duration::from_millis(0),
            rtt_variance: Duration::from_millis(0),
            loss: LossStats::new(0, 0),
        }
    }
}