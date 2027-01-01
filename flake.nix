{
  description = "Apps for Paperside, the firmware for BOOX Picco";

  # The same compiler and tools as the firmware.
  inputs.paperside.url = "github:andreyantipov/paperside";

  outputs =
    { paperside, ... }:
    {
      inherit (paperside) devShells formatter;
    };
}
