//! The trims of the servos, kept in the `nvs` partition of the flash.
//!
//! Writing stops the chip for some hundredths of a second, so it happens only after `buho trim --save`.

use buho_core::Trims;
use embassy_embedded_hal::adapter::BlockingAsync;
use esp_bootloader_esp_idf::partitions::{
    DataPartitionSubType, PARTITION_TABLE_MAX_LEN, PartitionType, read_partition_table,
};
use esp_hal::peripherals::FLASH;
use esp_storage::FlashStorage;
use sequential_storage::cache::{Cache, Uncached};
use sequential_storage::map::{MapConfig, MapStorage};

use crate::shared::SAVE;

type Flash = BlockingAsync<FlashStorage<'static>>;
type Map = MapStorage<u8, Flash, Cache<Uncached, Uncached, Uncached, u8>>;

const TRIMS: u8 = 1;
const LIMIT_DEG: f32 = 20.0;

/// The partition.
pub struct Store(Map);

impl Store {
    /// Finds the partition in the table that `espflash` wrote.
    pub fn new(flash: FLASH<'static>) -> Result<Self, &'static str> {
        let mut flash = FlashStorage::new(flash);
        let mut buf = [0u8; PARTITION_TABLE_MAX_LEN];
        let range = {
            let table = read_partition_table(&mut flash, &mut buf).map_err(|_| "no partition table")?;
            let nvs = table
                .find_partition(PartitionType::Data(DataPartitionSubType::Nvs))
                .map_err(|_| "bad partition table")?
                .ok_or("no nvs partition")?;
            nvs.offset()..nvs.offset() + nvs.len()
        };
        let config = MapConfig::<Flash>::try_new(range).map_err(|_| "bad nvs partition")?;
        Ok(Self(MapStorage::new(BlockingAsync::new(flash), config, Cache::new_uncached())))
    }

    /// The saved trims, or none. A value that makes no sense is ignored.
    pub async fn load(&mut self) -> Trims {
        let mut buf = [0u8; 64];
        let Ok(Some(value)) = self.0.fetch_item::<&[u8]>(&mut buf, &TRIMS).await else { return Trims::default() };
        let (Some(yaw), Some(pitch), 8) = (value.first_chunk(), value.last_chunk(), value.len()) else {
            return Trims::default();
        };
        let trims = Trims { yaw: f32::from_le_bytes(*yaw), pitch: f32::from_le_bytes(*pitch) };
        let sane = |t: f32| t.is_finite() && t.abs() <= LIMIT_DEG;
        if sane(trims.yaw) && sane(trims.pitch) { trims } else { Trims::default() }
    }

    async fn save(&mut self, trims: Trims) -> bool {
        let mut value = [0u8; 8];
        value[..4].copy_from_slice(&trims.yaw.to_le_bytes());
        value[4..].copy_from_slice(&trims.pitch.to_le_bytes());
        self.0.store_item(&mut [0u8; 64], &TRIMS, &value.as_slice()).await.is_ok()
    }
}

/// Saves what is asked for.
#[embassy_executor::task]
pub async fn run(mut store: Store) {
    loop {
        let trims = SAVE.wait().await;
        if store.save(trims).await {
            log::info!("trims kept: yaw {}, pitch {}", trims.yaw, trims.pitch);
        } else {
            log::error!("the flash did not take the trims");
        }
    }
}
