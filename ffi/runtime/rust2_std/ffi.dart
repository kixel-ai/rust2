/// What a rust2 export's generated Dart binding uses of rust2-std: its C layouts, which
/// `rust2/std.h` declares, and the conversions between them and its types. An app needs
/// none of it.
library;

export 'src/std.dart'
    hide
        Cancelable,
        Cancelled,
        Err,
        IpAddr,
        Ipv4Addr,
        Ipv6Addr,
        Mut,
        None,
        Ok,
        Option,
        PathBuf,
        Result,
        RustDuration,
        SeekFrom,
        SeekableReader,
        SocketAddr,
        SocketAddrV4,
        SocketAddrV6,
        Some,
        U64,
        UnitException,
        Waker;
