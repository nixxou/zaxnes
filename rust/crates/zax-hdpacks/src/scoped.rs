//! The work of a frame shared among threads that end before it returns, for a build without
//! rayon (the libretro core: a frontend unloads the library, which threads left running would
//! outlive).

/// Runs `work` on each of `items`, the items split in as many runs as there are cores, each run
/// on a thread of its own; returns once every thread is done (a thread's panic goes on in the
/// caller).
pub fn for_each_part<I: Send>(mut items: Vec<I>, work: impl Fn(I) + Sync) {
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .min(items.len())
        .max(1);
    if threads == 1 {
        items.into_iter().for_each(&work);
        return;
    }
    let per = items.len().div_ceil(threads);
    let work = &work;
    std::thread::scope(|scope| {
        while !items.is_empty() {
            let part: Vec<I> = items.drain(..per.min(items.len())).collect();
            scope.spawn(move || part.into_iter().for_each(work));
        }
    });
}
