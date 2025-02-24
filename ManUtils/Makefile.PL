use ExtUtils::MakeMaker;

WriteMakefile(
    NAME => 'ManUtils',
    VERSION_FROM => 'ManUtils.pm',
    LICENSE => 'mit',
    NO_MYMETA => 1,
    MIN_PERL_VERSION => 'v5.36',
    LDFROM => 'ManUtils.o ../web/target/release/libweb.a -lpthread',
);
