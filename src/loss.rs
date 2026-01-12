#[derive(Debug, Clone,PartialEq, Eq)]
pub enum LossStats {
    //insufficient data to determine loss cause
   Unknown,
    // Packet loss likely caused by network congestion
    LikelyNetwork,

    // Packet loss likely caused by the sender's kernel
    LikelyKernel,

    // Packet loss likely caused by the receiver
    LikelyReciever,
}

