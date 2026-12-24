//! Sub-asignador ligero de memoria GPU (`VkDeviceMemory`) con slabs de 16 MB y free-list.
//! Evita llamar `vkAllocateMemory` por cada buffer/textura (límite `maxMemoryAllocationCount`
//! en drivers Android y mejor localidad de caché en GPUs móviles TBDR).
//! Las asignaciones grandes (> 8 MB) o especiales (`LAZILY_ALLOCATED`) caen a bloque dedicado.

#[cfg(target_os = "android")]
use ash::vk;

#[cfg(target_os = "android")]
const SLAB_SIZE: vk::DeviceSize = 16 * 1024 * 1024;
#[cfg(target_os = "android")]
const MAX_POOLED_SIZE: vk::DeviceSize = 8 * 1024 * 1024;

#[cfg(target_os = "android")]
#[derive(Clone, Copy, Debug)]
pub(crate) struct GpuAllocation {
    pub(crate) memory: vk::DeviceMemory,
    pub(crate) offset: vk::DeviceSize,
    pub(crate) size: vk::DeviceSize,
    slab_index: Option<usize>,
}

#[cfg(target_os = "android")]
struct FreeBlock {
    offset: vk::DeviceSize,
    size: vk::DeviceSize,
}

#[cfg(target_os = "android")]
struct MemorySlab {
    memory: vk::DeviceMemory,
    mem_type_index: u32,
    size: vk::DeviceSize,
    free_list: Vec<FreeBlock>,
}

#[cfg(target_os = "android")]
pub(crate) struct GpuMemoryPool {
    slabs: Vec<MemorySlab>,
}

#[cfg(target_os = "android")]
fn align_up(value: vk::DeviceSize, alignment: vk::DeviceSize) -> vk::DeviceSize {
    let a = alignment.max(1);
    ((value + a - 1) / a) * a
}

#[cfg(target_os = "android")]
impl GpuMemoryPool {
    pub(crate) fn new() -> Self {
        Self { slabs: Vec::new() }
    }

    pub(crate) fn allocate(
        &mut self,
        dev: &ash::Device,
        mem_type_index: u32,
        reqs: vk::MemoryRequirements,
    ) -> Result<GpuAllocation, String> {
        let size = reqs.size.max(1);
        let align = reqs.alignment.max(1);

        if size > MAX_POOLED_SIZE {
            return Self::allocate_dedicated(dev, mem_type_index, size);
        }

        // Intenta reutilizar un hueco existente (first-fit con alineación y merge).
        for (slab_idx, slab) in self.slabs.iter_mut().enumerate() {
            if slab.mem_type_index != mem_type_index {
                continue;
            }
            for free_idx in 0..slab.free_list.len() {
                let blk_off = slab.free_list[free_idx].offset;
                let blk_end = blk_off + slab.free_list[free_idx].size;
                let aligned = align_up(blk_off, align);
                let end = match aligned.checked_add(size) {
                    Some(v) => v,
                    None => continue,
                };
                if end <= blk_end {
                    slab.free_list.remove(free_idx);
                    if aligned > blk_off {
                        slab.free_list.push(FreeBlock {
                            offset: blk_off,
                            size: aligned - blk_off,
                        });
                    }
                    if end < blk_end {
                        slab.free_list.push(FreeBlock {
                            offset: end,
                            size: blk_end - end,
                        });
                    }
                    return Ok(GpuAllocation {
                        memory: slab.memory,
                        offset: aligned,
                        size,
                        slab_index: Some(slab_idx),
                    });
                }
            }
        }

        // Crea un slab nuevo de 16 MB (o alineado si hiciera falta).
        let alloc_size = SLAB_SIZE.max(align_up(size, align));
        let info = vk::MemoryAllocateInfo::default()
            .allocation_size(alloc_size)
            .memory_type_index(mem_type_index);
        let memory = unsafe { dev.allocate_memory(&info, None) }
            .map_err(|e| format!("Error reservando slab de memoria Vulkan: {e}"))?;
        let mut free_list = Vec::new();
        if size < alloc_size {
            free_list.push(FreeBlock {
                offset: size,
                size: alloc_size - size,
            });
        }
        let slab_index = self.slabs.len();
        self.slabs.push(MemorySlab {
            memory,
            mem_type_index,
            size: alloc_size,
            free_list,
        });
        Ok(GpuAllocation {
            memory,
            offset: 0,
            size,
            slab_index: Some(slab_index),
        })
    }

    pub(crate) fn allocate_dedicated(
        dev: &ash::Device,
        mem_type_index: u32,
        size: vk::DeviceSize,
    ) -> Result<GpuAllocation, String> {
        let info = vk::MemoryAllocateInfo::default()
            .allocation_size(size.max(1))
            .memory_type_index(mem_type_index);
        let memory = unsafe { dev.allocate_memory(&info, None) }
            .map_err(|e| format!("Error reservando memoria dedicada Vulkan: {e}"))?;
        Ok(GpuAllocation {
            memory,
            offset: 0,
            size: size.max(1),
            slab_index: None,
        })
    }

    pub(crate) unsafe fn free(&mut self, dev: &ash::Device, alloc: GpuAllocation) {
        let Some(slab_idx) = alloc.slab_index else {
            unsafe {
                dev.free_memory(alloc.memory, None);
            }
            return;
        };
        if let Some(slab) = self.slabs.get_mut(slab_idx) {
            if alloc.offset + alloc.size <= slab.size {
                slab.free_list.push(FreeBlock {
                    offset: alloc.offset,
                    size: alloc.size,
                });
                slab.free_list.sort_by_key(|b| b.offset);
                let mut merged: Vec<FreeBlock> = Vec::with_capacity(slab.free_list.len());
                for blk in slab.free_list.drain(..) {
                    if let Some(last) = merged.last_mut() {
                        if last.offset + last.size == blk.offset {
                            last.size += blk.size;
                            continue;
                        }
                    }
                    merged.push(blk);
                }
                slab.free_list = merged;
            }
        }
    }

    pub(crate) unsafe fn destroy_all(&mut self, dev: &ash::Device) {
        for slab in self.slabs.drain(..) {
            unsafe {
                dev.free_memory(slab.memory, None);
            }
        }
    }
}
