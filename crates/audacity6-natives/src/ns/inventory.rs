//! GTA VI `INVENTORY` native functions (26 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `INVENTORY::INVENTORY_GET_CHILDREN_IN_SLOT_COUNT` — Native ID `0x60C53ABAFCC11B47` (`corroborated`).
///
/// - FiveM Lua alias: `InventoryGetChildrenInSlotCount`
/// - C++ signature: `int INVENTORY_GET_CHILDREN_IN_SLOT_COUNT(int p0, Any p1, Hash p2)`
#[doc(alias = "INVENTORY_GET_CHILDREN_IN_SLOT_COUNT")]
#[doc(alias = "InventoryGetChildrenInSlotCount")]
#[inline]
pub fn inventory_get_children_in_slot_count(p0: i32, p1: Any, p2: Hash) -> i32 {
    invoke(0x60C53ABAFCC11B47, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::INVENTORY_GET_GUID_FROM_ITEMID` — Native ID `0xE7A37576779202C1` (`corroborated`).
///
/// - FiveM Lua alias: `InventoryGetGuidFromItemid`
/// - C++ signature: `BOOL INVENTORY_GET_GUID_FROM_ITEMID(int p0, Any p1, Hash p2, Hash p3, Any p4)`
#[doc(alias = "INVENTORY_GET_GUID_FROM_ITEMID")]
#[doc(alias = "InventoryGetGuidFromItemid")]
#[inline]
pub fn inventory_get_guid_from_itemid(p0: i32, p1: Any, p2: Hash, p3: Hash, p4: Any) -> bool {
    invoke(0xE7A37576779202C1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `INVENTORY::INVENTORY_GET_INVENTORY_ITEM` — Native ID `0x3B546F7668FF1710` (`corroborated`).
///
/// - FiveM Lua alias: `InventoryGetInventoryItem`
/// - C++ signature: `BOOL INVENTORY_GET_INVENTORY_ITEM(int p0, Any p1, Any p2, BOOL p3)`
#[doc(alias = "INVENTORY_GET_INVENTORY_ITEM")]
#[doc(alias = "InventoryGetInventoryItem")]
#[inline]
pub fn inventory_get_inventory_item(p0: i32, p1: Any, p2: Any, p3: bool) -> bool {
    invoke(0x3B546F7668FF1710, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `INVENTORY::_0x370F26D5ED02CF31` — Native ID `0x370F26D5ED02CF31` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x370F26D5ED02CF31`
/// - C++ signature: `int _0x370F26D5ED02CF31(int p0, int p1)`
#[doc(alias = "_0x370F26D5ED02CF31")]
#[doc(alias = "N_0x370F26D5ED02CF31")]
#[inline]
pub fn _0x370f26d5ed02cf31(p0: i32, p1: i32) -> i32 {
    invoke(0x370F26D5ED02CF31, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INVENTORY::_0x406BB357E4B54984` — Native ID `0x406BB357E4B54984` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x406BB357E4B54984`
/// - C++ signature: `int _0x406BB357E4B54984(Entity p0)`
#[doc(alias = "_0x406BB357E4B54984")]
#[doc(alias = "N_0x406BB357E4B54984")]
#[inline]
pub fn _0x406bb357e4b54984(p0: Entity) -> i32 {
    invoke(0x406BB357E4B54984, |args| {
        push_arg(args, &p0);
    })
}

/// `INVENTORY::_0x8F1FD60C134D4A0C` — Native ID `0x8F1FD60C134D4A0C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F1FD60C134D4A0C`
/// - C++ signature: `int _0x8F1FD60C134D4A0C(int p0)`
#[doc(alias = "_0x8F1FD60C134D4A0C")]
#[doc(alias = "N_0x8F1FD60C134D4A0C")]
#[inline]
pub fn _0x8f1fd60c134d4a0c(p0: i32) -> i32 {
    invoke(0x8F1FD60C134D4A0C, |args| {
        push_arg(args, &p0);
    })
}

/// `INVENTORY::_0x966C9177B27F5C85` — Native ID `0x966C9177B27F5C85` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x966C9177B27F5C85`
/// - C++ signature: `BOOL _0x966C9177B27F5C85(int p0)`
#[doc(alias = "_0x966C9177B27F5C85")]
#[doc(alias = "N_0x966C9177B27F5C85")]
#[inline]
pub fn _0x966c9177b27f5c85(p0: i32) -> bool {
    invoke(0x966C9177B27F5C85, |args| {
        push_arg(args, &p0);
    })
}

/// `INVENTORY::_0xE4281958371DFEEC` — Native ID `0xE4281958371DFEEC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE4281958371DFEEC`
/// - C++ signature: `int _0xE4281958371DFEEC(Entity p0)`
#[doc(alias = "_0xE4281958371DFEEC")]
#[doc(alias = "N_0xE4281958371DFEEC")]
#[inline]
pub fn _0xe4281958371dfeec(p0: Entity) -> i32 {
    invoke(0xE4281958371DFEEC, |args| {
        push_arg(args, &p0);
    })
}

/// `INVENTORY::_GET_DEFAULT_ITEM_SLOT_INFO` — Native ID `0xA827E8BD9BAD4E2C` (`guide`).
///
/// - FiveM Lua alias: `_GetDefaultItemSlotInfo`
/// - C++ signature: `Hash _GET_DEFAULT_ITEM_SLOT_INFO(int p0, Hash p1, Hash p2)`
#[doc(alias = "_GET_DEFAULT_ITEM_SLOT_INFO")]
#[doc(alias = "_GetDefaultItemSlotInfo")]
#[inline]
pub fn _get_default_item_slot_info(p0: i32, p1: Hash, p2: Hash) -> Hash {
    invoke(0xA827E8BD9BAD4E2C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_GET_ITEM_ROLE_MAX_LEVEL_COUNT` — Native ID `0xF130826A5222E183` (`guide`).
///
/// - FiveM Lua alias: `_GetItemRoleMaxLevelCount`
/// - C++ signature: `int _GET_ITEM_ROLE_MAX_LEVEL_COUNT(int p0, int p1, Hash p2)`
#[doc(alias = "_GET_ITEM_ROLE_MAX_LEVEL_COUNT")]
#[doc(alias = "_GetItemRoleMaxLevelCount")]
#[inline]
pub fn _get_item_role_max_level_count(p0: i32, p1: i32, p2: Hash) -> i32 {
    invoke(0xF130826A5222E183, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_GET_ITEM_SLOT_MAX_COUNT` — Native ID `0x1D895AB517F1AF41` (`guide`).
///
/// - FiveM Lua alias: `_GetItemSlotMaxCount`
/// - C++ signature: `int _GET_ITEM_SLOT_MAX_COUNT(int p0, Hash p1, Hash p2)`
#[doc(alias = "_GET_ITEM_SLOT_MAX_COUNT")]
#[doc(alias = "_GetItemSlotMaxCount")]
#[inline]
pub fn _get_item_slot_max_count(p0: i32, p1: Hash, p2: Hash) -> i32 {
    invoke(0x1D895AB517F1AF41, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_CREATE_ITEM_COLLECTION_WITH_FILTER` — Native ID `0xC1A5C0029BF076F3` (`guide`).
///
/// - FiveM Lua alias: `_InventoryCreateItemCollectionWithFilter`
/// - C++ signature: `int _INVENTORY_CREATE_ITEM_COLLECTION_WITH_FILTER(int p0, Any p1, Any p2)`
#[doc(alias = "_INVENTORY_CREATE_ITEM_COLLECTION_WITH_FILTER")]
#[doc(alias = "_InventoryCreateItemCollectionWithFilter")]
#[inline]
pub fn _inventory_create_item_collection_with_filter(p0: i32, p1: Any, p2: Any) -> i32 {
    invoke(0xC1A5C0029BF076F3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_EQUIP_ITEM_WITH_GUID` — Native ID `0x7AD89F2F8CBCEE1D` (`guide`).
///
/// - FiveM Lua alias: `_InventoryEquipItemWithGuid`
/// - C++ signature: `int _INVENTORY_EQUIP_ITEM_WITH_GUID(int p0, Any p1, BOOL p2, Hash p3)`
#[doc(alias = "_INVENTORY_EQUIP_ITEM_WITH_GUID")]
#[doc(alias = "_InventoryEquipItemWithGuid")]
#[inline]
pub fn _inventory_equip_item_with_guid(p0: i32, p1: Any, p2: bool, p3: Hash) -> i32 {
    invoke(0x7AD89F2F8CBCEE1D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `INVENTORY::_INVENTORY_GET_FULL_INVENTORY_ITEM_DATA` — Native ID `0x4FC0409EFDA5E4E0` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetFullInventoryItemData`
/// - C++ signature: `Any _INVENTORY_GET_FULL_INVENTORY_ITEM_DATA(int p0, int p1)`
#[doc(alias = "_INVENTORY_GET_FULL_INVENTORY_ITEM_DATA")]
#[doc(alias = "_InventoryGetFullInventoryItemData")]
#[inline]
pub fn _inventory_get_full_inventory_item_data(p0: i32, p1: i32) -> Any {
    invoke(0x4FC0409EFDA5E4E0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ID_FROM_PED` — Native ID `0x5C09919CEC2DCB5D` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryIdFromPed`
/// - C++ signature: `int _INVENTORY_GET_INVENTORY_ID_FROM_PED(Entity p0)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ID_FROM_PED")]
#[doc(alias = "_InventoryGetInventoryIdFromPed")]
#[inline]
pub fn _inventory_get_inventory_id_from_ped(p0: Entity) -> i32 {
    invoke(0x5C09919CEC2DCB5D, |args| {
        push_arg(args, &p0);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_CHILD` — Native ID `0xD4C7C4BB3265B7A0` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryItemChild`
/// - C++ signature: `BOOL _INVENTORY_GET_INVENTORY_ITEM_CHILD(int p0, Any p1, int p2, Any p3)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ITEM_CHILD")]
#[doc(alias = "_InventoryGetInventoryItemChild")]
#[inline]
pub fn _inventory_get_inventory_item_child(p0: i32, p1: Any, p2: i32, p3: Any) -> bool {
    invoke(0xD4C7C4BB3265B7A0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_COMPATIBLE_SLOTS` — Native ID `0x6F84BBD7653AC349` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryItemCompatibleSlots`
/// - C++ signature: `BOOL _INVENTORY_GET_INVENTORY_ITEM_COMPATIBLE_SLOTS(Hash p0, Any p1, int p2)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ITEM_COMPATIBLE_SLOTS")]
#[doc(alias = "_InventoryGetInventoryItemCompatibleSlots")]
#[inline]
pub fn _inventory_get_inventory_item_compatible_slots(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x6F84BBD7653AC349, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_GUID` — Native ID `0xFDC7DDEE3681F2DC` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryItemCountWithGuid`
/// - C++ signature: `int _INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_GUID(int p0, Any p1, BOOL p2)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_GUID")]
#[doc(alias = "_InventoryGetInventoryItemCountWithGuid")]
#[inline]
pub fn _inventory_get_inventory_item_count_with_guid(p0: i32, p1: Any, p2: bool) -> i32 {
    invoke(0xFDC7DDEE3681F2DC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_ITEMID` — Native ID `0x0368842118780FA2` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryItemCountWithItemid`
/// - C++ signature: `int _INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_ITEMID(int p0, Hash p1, BOOL p2)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_ITEMID")]
#[doc(alias = "_InventoryGetInventoryItemCountWithItemid")]
#[inline]
pub fn _inventory_get_inventory_item_count_with_itemid(p0: i32, p1: Hash, p2: bool) -> i32 {
    invoke(0x0368842118780FA2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_EQUIPPED_IN_SLOT` — Native ID `0x4DA0A53541FEDA8E` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryItemEquippedInSlot`
/// - C++ signature: `BOOL _INVENTORY_GET_INVENTORY_ITEM_EQUIPPED_IN_SLOT(int p0, Any p1, Hash p2, int p3, Any p4)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ITEM_EQUIPPED_IN_SLOT")]
#[doc(alias = "_InventoryGetInventoryItemEquippedInSlot")]
#[inline]
pub fn _inventory_get_inventory_item_equipped_in_slot(p0: i32, p1: Any, p2: Hash, p3: i32, p4: Any) -> bool {
    invoke(0x4DA0A53541FEDA8E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_FIT_SLOT` — Native ID `0x90507B02466E01E9` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetInventoryItemFitSlot`
/// - C++ signature: `BOOL _INVENTORY_GET_INVENTORY_ITEM_FIT_SLOT(Hash p0, Any p1, int p2)`
#[doc(alias = "_INVENTORY_GET_INVENTORY_ITEM_FIT_SLOT")]
#[doc(alias = "_InventoryGetInventoryItemFitSlot")]
#[inline]
pub fn _inventory_get_inventory_item_fit_slot(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x90507B02466E01E9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_GET_ITEM_FROM_COLLECTION_INDEX` — Native ID `0x2C0326487D05DB3C` (`guide`).
///
/// - FiveM Lua alias: `_InventoryGetItemFromCollectionIndex`
/// - C++ signature: `BOOL _INVENTORY_GET_ITEM_FROM_COLLECTION_INDEX(int p0, int p1, Any p2)`
#[doc(alias = "_INVENTORY_GET_ITEM_FROM_COLLECTION_INDEX")]
#[doc(alias = "_InventoryGetItemFromCollectionIndex")]
#[inline]
pub fn _inventory_get_item_from_collection_index(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x2C0326487D05DB3C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_INVENTORY_RELEASE_ITEM_COLLECTION` — Native ID `0xE6BD179ABD5D0CC5` (`guide`).
///
/// - FiveM Lua alias: `_InventoryReleaseItemCollection`
/// - C++ signature: `BOOL _INVENTORY_RELEASE_ITEM_COLLECTION(int p0)`
#[doc(alias = "_INVENTORY_RELEASE_ITEM_COLLECTION")]
#[doc(alias = "_InventoryReleaseItemCollection")]
#[inline]
pub fn _inventory_release_item_collection(p0: i32) -> bool {
    invoke(0xE6BD179ABD5D0CC5, |args| {
        push_arg(args, &p0);
    })
}

/// `INVENTORY::_INVENTORY_SWAP_INVENTORY_ITEM` — Native ID `0xE4325CEB0D8AC296` (`guide`).
///
/// - FiveM Lua alias: `_InventorySwapInventoryItem`
/// - C++ signature: `int _INVENTORY_SWAP_INVENTORY_ITEM(int p0, Any p1)`
#[doc(alias = "_INVENTORY_SWAP_INVENTORY_ITEM")]
#[doc(alias = "_InventorySwapInventoryItem")]
#[inline]
pub fn _inventory_swap_inventory_item(p0: i32, p1: Any) -> i32 {
    invoke(0xE4325CEB0D8AC296, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INVENTORY::_INVENTORY_USE_MISSION_INVENTORY` — Native ID `0x439300A7595560A9` (`guide`).
///
/// - FiveM Lua alias: `_InventoryUseMissionInventory`
/// - C++ signature: `BOOL _INVENTORY_USE_MISSION_INVENTORY(BOOL p0, Any p1, BOOL p2)`
#[doc(alias = "_INVENTORY_USE_MISSION_INVENTORY")]
#[doc(alias = "_InventoryUseMissionInventory")]
#[inline]
pub fn _inventory_use_mission_inventory(p0: bool, p1: Any, p2: bool) -> bool {
    invoke(0x439300A7595560A9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INVENTORY::_SET_ITEM_PROMPT_INFO_REQUEST` — Native ID `0xCAF09BEC02BE2E2B` (`guide`).
///
/// - FiveM Lua alias: `_SetItemPromptInfoRequest`
/// - C++ signature: `void _SET_ITEM_PROMPT_INFO_REQUEST(Entity p0, Any p1)`
#[doc(alias = "_SET_ITEM_PROMPT_INFO_REQUEST")]
#[doc(alias = "_SetItemPromptInfoRequest")]
#[inline]
pub fn _set_item_prompt_info_request(p0: Entity, p1: Any) {
    invoke(0xCAF09BEC02BE2E2B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
