pub fn run(
    _: usize,
    _: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tx: std::sync::mpsc::Sender<Result<u64, ()>>,
) {
    let _ = tx.send(Err(()));
}
