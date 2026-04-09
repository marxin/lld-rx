use lld_rx::link_native;

fn main() {
    let args = ["-shared", "-o", "liby.so", "main2.o"]
        .into_iter()
        .map(|arg| arg.to_string())
        .collect();

    let result = link_native(args);
    dbg!(&result);

    let args = ["-shared", "-o", "libz.so", "main.o"]
        .into_iter()
        .map(|arg| arg.to_string())
        .collect();

    let result = link_native(args);
    dbg!(&result);
}
