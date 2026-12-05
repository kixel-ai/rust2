/// What a rust2 export's generated Dart binding uses of rust2-std: its C layouts, which
/// `rust2/std.h` declares, and the conversions between them and its types. An app needs
/// none of it.
library;

export 'src/std.dart'
    hide
        Cancelable,
        Cancelled,
        IpAddr,
        Ipv4Addr,
        Ipv6Addr,
        Mut,
        PathBuf,
        RustDuration,
        SeekFrom,
        SeekableReader,
        SocketAddr,
        SocketAddrV4,
        SocketAddrV6,
        U64,
        Waker;
