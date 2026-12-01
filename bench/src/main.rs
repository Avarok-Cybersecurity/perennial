//! Runs one benchmark cell and prints one JSON line on stdout.
//! Usage: perennial-bench <family> <contender> <workload> <n>
//! Families: ordmap, hashmap, vector, resolver. `list <n,n,...>` prints every measured cell.

mod cell;
mod keys;
mod maps;
mod resolver;
mod vectors;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("list") {
        let sizes: Vec<usize> = args
            .get(1)
            .unwrap_or_else(|| fail("usage: perennial-bench list <n,n,...>"))
            .split(',')
            .map(|s| s.parse().unwrap_or_else(|_| fail("sizes must be integers")))
            .collect();
        for line in cell::all_cells(&sizes) {
            println!("{line}");
        }
        return;
    }
    let [family, contender, workload, n] = args.as_slice() else {
        eprintln!("usage: perennial-bench <family> <contender> <workload> <n> | list <n,n,...>");
        std::process::exit(2);
    };
    let n: usize = n.parse().unwrap_or_else(|_| fail("n must be an integer"));
    let job = cell::job(family, contender, workload, n)
        .unwrap_or_else(|| fail(&format!("unknown cell {family}/{contender}/{workload}")));
    let ops = job.ops(n);
    job.run(); // warm-up
    let mut samples: Vec<f64> = (0..cell::SAMPLES)
        .map(|_| job.run().as_nanos() as f64 / ops as f64)
        .collect();
    samples.sort_by(f64::total_cmp);
    println!(
        "{{\"family\":\"{family}\",\"contender\":\"{contender}\",\"version\":\"{}\",\"workload\":\"{workload}\",\"n\":{n},\"ops\":{ops},\"nsPerOp\":{:.3},\"samples\":{}}}",
        cell::version(contender),
        samples[samples.len() / 2],
        cell::SAMPLES
    );
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}
