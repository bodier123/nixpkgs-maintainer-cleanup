{ lib, stdenv, otherBuilder }:
let
  settings.meta.maintainers = [ lib.maintainers.alice ];
in
stdenv.mkDerivation {
  maintainers = [ lib.maintainers.alice ];
  passthru.meta.maintainers = [ lib.maintainers.alice ];
  passthru.example = { maintainers = makeMaintainers alice; };
  passthru.other = otherBuilder { meta.maintainers = [ lib.maintainers.alice ]; };
  meta = {
    nested.maintainers = [ lib.maintainers.alice ];
    maintainers = with lib.maintainers; [ alice bob ];
  };
}
