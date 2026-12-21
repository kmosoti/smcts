# `g15-01` Phase 1 Readiness Probe

This record captures the read-only `ssh g15` hardware and toolchain probe executed on `2026-12-21` without creating a GPU lease or deploying Phase 1 artifacts.

## Observed Host Environment (`g15-01`)

- **Kernel and OS.** `Linux g15-01 7.4.0-rc6 #1-NixOS SMP PREEMPT_DYNAMIC @315532800 x86_64 GNU/Linux`.
- **Nix and glibc.** `nix (Nix) 2.35.6`, `ldd (GNU libc) 2.44`.
- **CPU and RAM.** `AMD Ryzen 7 5800H` (`16` logical CPUs), `7.1 GiB` total RAM (`2.5 GiB` free, `6.1 GiB` available), `1.8 GiB` swap.
- **Storage.** `/dev/nvme0n1p2` `468G` (`338G` free, `24%` used).

## Observed GPU, CUDA, and Vulkan Status

- **GPU and driver.** `NVIDIA GeForce RTX 3050 Ti Laptop GPU, 620.85.02, 4096 MiB, 8.6` (`sm_86`).
- **CUDA toolkit.** `nvcc` reports `Cuda compilation tools, release 13.5, V13.5.37` (`Build cuda_13.5.r13.5/compiler.39125733_0`); `/run/opengl-driver/lib/libcuda.so.1` links to `libcuda.so.620.85.02`; `/dev/nvidia0`, `/dev/nvidiactl`, `/dev/nvidia-uvm`, and `/dev/nvidia-uvm-tools` are present.
- **Vulkan over headless SSH.** `vulkaninfo` is absent from default `PATH`. `/run/opengl-driver/share/vulkan/icd.d/nvidia_icd.json` (`api_version: 1.4.357`) and Mesa ICDs exist, but running `nix shell nixpkgs#vulkan-tools -c vulkaninfo --summary` without a display session fails on `/dev/dri/card0` permissions and `VK_KHR_display` (`vkGetPhysicalDeviceDisplayPropertiesKHR failed with ERROR_UNKNOWN`).

## Phase 1 (`E7`) Operational Decision

Phase 1 JEPA training and evaluation on `g15-01` must target CUDA `sm_86` (CUDA `13.5`, fitting inside the `4096 MiB` VRAM ceiling and `7.1 GiB` host RAM budget) or headless compute without display surface extensions. Phase 0 performs zero GPU workloads on `g15-01`.
