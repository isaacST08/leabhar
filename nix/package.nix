{
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "leabhar";
  version = "0.0.0";

  src = ../.;

  cargoHash = "sha256-mH2a47xiyW+s0WtJOJJoaX8E/JltSx0kfLCoMo3H+as=";

  meta = {
    description = "Leabhar - A digital library to store links for a project";
    homepage = "https://codeberg.org/isaacST08/leabhar/";
    license = lib.licenses.mit;
    mainProgram = "leabhar";
    platforms = with lib.platforms; lib.flatten [linux darwin];
  };
})
