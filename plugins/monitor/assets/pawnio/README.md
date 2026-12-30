# PawnIO modules

`IntelMSR.bin` and `AMDFamily17.bin`: signed builds from https://github.com/namazso/PawnIO.Modules, release 0.2.12
(`release_0_2_12.zip`, sha256 `09698897ce19b92f1043a2e322cfcf0b1fe823e0b576971b178a65244fb0af9d`), unchanged. LGPL-2.1, see `COPYING`.

They are small programs for the PawnIO driver, which only runs signed ones. Monitor uses them to read the temperature of the
processor when that driver is already installed (https://pawnio.eu). It never installs the driver.
