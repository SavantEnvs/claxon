/* Linked into every fuzz binary by mayhem/build.sh.
 * - Leak detection off at build time (ASan/UBSan stay on).
 * - A non-empty DWARF-3 compilation unit placed FIRST at link time: rustc's prebuilt ASan runtime carries
 *   DWARF 5, and the gate/triage read the version of the first CU in .debug_info. */
int __lsan_is_turned_off(void) { return 1; }
int __mayhem_dwarf3_anchor;
