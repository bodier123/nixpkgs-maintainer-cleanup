{ lib, stdenv }:
stdenv.mkDerivation {
  description = "café, alice";
  meta.maintainers = with lib.maintainers; [
    # bob is the primary contact
    bob lib.maintainers.alice (alice) alice carol
  ];
  passthru.maintainers = [ lib.maintainers.alice ];
}
