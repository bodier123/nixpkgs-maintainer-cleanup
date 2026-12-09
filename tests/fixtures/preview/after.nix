{ lib, stdenv }:
stdenv.mkDerivation {
  description = "café, alice";
  meta.maintainers = with lib.maintainers; [
    # bob is the primary contact
    bob    carol
  ];
  passthru.maintainers = [ lib.maintainers.alice ];
}
