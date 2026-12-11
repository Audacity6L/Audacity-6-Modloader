//! GTA VI `ITEMDATABASE` native functions (57 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `ITEMDATABASE::ITEMDATABASE_FILLOUT_ITEM_BY_NAME` — Native ID `0x82CBE33BD59EF411` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `ItemdatabaseFilloutItemByName`
/// - C++ signature: `BOOL ITEMDATABASE_FILLOUT_ITEM_BY_NAME(Hash p0, Any p1, int p2)`
#[doc(alias = "ITEMDATABASE_FILLOUT_ITEM_BY_NAME")]
#[doc(alias = "ItemdatabaseFilloutItemByName")]
#[inline]
pub fn itemdatabase_fillout_item_by_name(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x82CBE33BD59EF411, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::ITEMDATABASE_FILLOUT_ITEM_EFFECT_ID_INFO` — Native ID `0xD802E54030D2C9F2` (`corroborated`).
///
/// - FiveM Lua alias: `ItemdatabaseFilloutItemEffectIdInfo`
/// - C++ signature: `BOOL ITEMDATABASE_FILLOUT_ITEM_EFFECT_ID_INFO(Hash p0, Any p1, int p2)`
#[doc(alias = "ITEMDATABASE_FILLOUT_ITEM_EFFECT_ID_INFO")]
#[doc(alias = "ItemdatabaseFilloutItemEffectIdInfo")]
#[inline]
pub fn itemdatabase_fillout_item_effect_id_info(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0xD802E54030D2C9F2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::ITEMDATABASE_FILLOUT_ITEM_INFO` — Native ID `0x4023EC4D016F5443` (`corroborated`).
///
/// - FiveM Lua alias: `ItemdatabaseFilloutItemInfo`
/// - C++ signature: `BOOL ITEMDATABASE_FILLOUT_ITEM_INFO(Hash p0, Any p1, int p2)`
#[doc(alias = "ITEMDATABASE_FILLOUT_ITEM_INFO")]
#[doc(alias = "ItemdatabaseFilloutItemInfo")]
#[inline]
pub fn itemdatabase_fillout_item_info(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x4023EC4D016F5443, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::ITEMDATABASE_IS_BUYABLE_AWARD_VALID` — Native ID `0xC05BDDEBB318ACDF` (`corroborated`).
///
/// - FiveM Lua alias: `ItemdatabaseIsBuyableAwardValid`
/// - C++ signature: `BOOL ITEMDATABASE_IS_BUYABLE_AWARD_VALID(int p0, Hash p1)`
#[doc(alias = "ITEMDATABASE_IS_BUYABLE_AWARD_VALID")]
#[doc(alias = "ItemdatabaseIsBuyableAwardValid")]
#[inline]
pub fn itemdatabase_is_buyable_award_valid(p0: i32, p1: Hash) -> bool {
    invoke(0xC05BDDEBB318ACDF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_0x007D089A5F4A8CBA` — Native ID `0x007D089A5F4A8CBA` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x007D089A5F4A8CBA`
/// - C++ signature: `Hash _0x007D089A5F4A8CBA(int p0, int p1)`
#[doc(alias = "_0x007D089A5F4A8CBA")]
#[doc(alias = "N_0x007D089A5F4A8CBA")]
#[inline]
pub fn _0x007d089a5f4a8cba(p0: i32, p1: i32) -> Hash {
    invoke(0x007D089A5F4A8CBA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_0x0EDEAC7A7A8ED961` — Native ID `0x0EDEAC7A7A8ED961` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0EDEAC7A7A8ED961`
/// - C++ signature: `int _0x0EDEAC7A7A8ED961(int p0, int p1)`
#[doc(alias = "_0x0EDEAC7A7A8ED961")]
#[doc(alias = "N_0x0EDEAC7A7A8ED961")]
#[inline]
pub fn _0x0edeac7a7a8ed961(p0: i32, p1: i32) -> i32 {
    invoke(0x0EDEAC7A7A8ED961, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_0x3E2BAA92DAD86190` — Native ID `0x3E2BAA92DAD86190` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3E2BAA92DAD86190`
/// - C++ signature: `BOOL _0x3E2BAA92DAD86190(int p0, int p1)`
#[doc(alias = "_0x3E2BAA92DAD86190")]
#[doc(alias = "N_0x3E2BAA92DAD86190")]
#[inline]
pub fn _0x3e2baa92dad86190(p0: i32, p1: i32) -> bool {
    invoke(0x3E2BAA92DAD86190, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_0x3FBA615FA8BDD24A` — Native ID `0x3FBA615FA8BDD24A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x3FBA615FA8BDD24A`
/// - C++ signature: `BOOL _0x3FBA615FA8BDD24A(int p0, Any p1, int p2)`
#[doc(alias = "_0x3FBA615FA8BDD24A")]
#[doc(alias = "N_0x3FBA615FA8BDD24A")]
#[inline]
pub fn _0x3fba615fa8bdd24a(p0: i32, p1: Any, p2: i32) -> bool {
    invoke(0x3FBA615FA8BDD24A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0x47B8464CA68E127D` — Native ID `0x47B8464CA68E127D` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x47B8464CA68E127D`
/// - C++ signature: `BOOL _0x47B8464CA68E127D(Hash p0, Any p1, int p2)`
#[doc(alias = "_0x47B8464CA68E127D")]
#[doc(alias = "N_0x47B8464CA68E127D")]
#[inline]
pub fn _0x47b8464ca68e127d(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x47B8464CA68E127D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0x5A40EA054C33F259` — Native ID `0x5A40EA054C33F259` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5A40EA054C33F259`
/// - C++ signature: `Entity _0x5A40EA054C33F259(int p0, int p1, int p2)`
#[doc(alias = "_0x5A40EA054C33F259")]
#[doc(alias = "N_0x5A40EA054C33F259")]
#[inline]
pub fn _0x5a40ea054c33f259(p0: i32, p1: i32, p2: i32) -> Entity {
    invoke(0x5A40EA054C33F259, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0x8BFBFDE2CEE11699` — Native ID `0x8BFBFDE2CEE11699` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8BFBFDE2CEE11699`
/// - C++ signature: `BOOL _0x8BFBFDE2CEE11699(int p0, Any p1, int p2)`
#[doc(alias = "_0x8BFBFDE2CEE11699")]
#[doc(alias = "N_0x8BFBFDE2CEE11699")]
#[inline]
pub fn _0x8bfbfde2cee11699(p0: i32, p1: Any, p2: i32) -> bool {
    invoke(0x8BFBFDE2CEE11699, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0x8F4C0D000EAB7E44` — Native ID `0x8F4C0D000EAB7E44` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x8F4C0D000EAB7E44`
/// - C++ signature: `int _0x8F4C0D000EAB7E44(int p0, int p1, int p2)`
#[doc(alias = "_0x8F4C0D000EAB7E44")]
#[doc(alias = "N_0x8F4C0D000EAB7E44")]
#[inline]
pub fn _0x8f4c0d000eab7e44(p0: i32, p1: i32, p2: i32) -> i32 {
    invoke(0x8F4C0D000EAB7E44, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0xA3D6688E35566E81` — Native ID `0xA3D6688E35566E81` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA3D6688E35566E81`
/// - C++ signature: `BOOL _0xA3D6688E35566E81(int p0, int p1, Any p2, int p3)`
#[doc(alias = "_0xA3D6688E35566E81")]
#[doc(alias = "N_0xA3D6688E35566E81")]
#[inline]
pub fn _0xa3d6688e35566e81(p0: i32, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0xA3D6688E35566E81, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_0xA5E78ACDE0708B78` — Native ID `0xA5E78ACDE0708B78` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA5E78ACDE0708B78`
/// - C++ signature: `BOOL _0xA5E78ACDE0708B78(int p0, Any p1, int p2)`
#[doc(alias = "_0xA5E78ACDE0708B78")]
#[doc(alias = "N_0xA5E78ACDE0708B78")]
#[inline]
pub fn _0xa5e78acde0708b78(p0: i32, p1: Any, p2: i32) -> bool {
    invoke(0xA5E78ACDE0708B78, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0xCBAAABFE40F0766F` — Native ID `0xCBAAABFE40F0766F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCBAAABFE40F0766F`
/// - C++ signature: `Hash _0xCBAAABFE40F0766F(int p0, int p1)`
#[doc(alias = "_0xCBAAABFE40F0766F")]
#[doc(alias = "N_0xCBAAABFE40F0766F")]
#[inline]
pub fn _0xcbaaabfe40f0766f(p0: i32, p1: i32) -> Hash {
    invoke(0xCBAAABFE40F0766F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_0xCD3C022E858E82B5` — Native ID `0xCD3C022E858E82B5` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xCD3C022E858E82B5`
/// - C++ signature: `BOOL _0xCD3C022E858E82B5(int p0, Any p1, int p2)`
#[doc(alias = "_0xCD3C022E858E82B5")]
#[doc(alias = "N_0xCD3C022E858E82B5")]
#[inline]
pub fn _0xcd3c022e858e82b5(p0: i32, p1: Any, p2: i32) -> bool {
    invoke(0xCD3C022E858E82B5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0xD6970931B37304B3` — Native ID `0xD6970931B37304B3` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD6970931B37304B3`
/// - C++ signature: `Entity _0xD6970931B37304B3(int p0, Any p1, int p2)`
#[doc(alias = "_0xD6970931B37304B3")]
#[doc(alias = "N_0xD6970931B37304B3")]
#[inline]
pub fn _0xd6970931b37304b3(p0: i32, p1: Any, p2: i32) -> Entity {
    invoke(0xD6970931B37304B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0xD69755B93B2427DE` — Native ID `0xD69755B93B2427DE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD69755B93B2427DE`
/// - C++ signature: `BOOL _0xD69755B93B2427DE(Hash p0, int p1, Any p2, int p3, int p4, int p5)`
#[doc(alias = "_0xD69755B93B2427DE")]
#[doc(alias = "N_0xD69755B93B2427DE")]
#[inline]
pub fn _0xd69755b93b2427de(p0: Hash, p1: i32, p2: Any, p3: i32, p4: i32, p5: i32) -> bool {
    invoke(0xD69755B93B2427DE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `ITEMDATABASE::_0xF1F90ECDD790EABF` — Native ID `0xF1F90ECDD790EABF` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF1F90ECDD790EABF`
/// - C++ signature: `BOOL _0xF1F90ECDD790EABF(int p0, int p1, Any p2, int p3)`
#[doc(alias = "_0xF1F90ECDD790EABF")]
#[doc(alias = "N_0xF1F90ECDD790EABF")]
#[inline]
pub fn _0xf1f90ecdd790eabf(p0: i32, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0xF1F90ECDD790EABF, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_0xF84A314BE7F31CCE` — Native ID `0xF84A314BE7F31CCE` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF84A314BE7F31CCE`
/// - C++ signature: `BOOL _0xF84A314BE7F31CCE(int p0, Any p1, int p2)`
#[doc(alias = "_0xF84A314BE7F31CCE")]
#[doc(alias = "N_0xF84A314BE7F31CCE")]
#[inline]
pub fn _0xf84a314be7f31cce(p0: i32, p1: Any, p2: i32) -> bool {
    invoke(0xF84A314BE7F31CCE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_0xFFE079C8E451C6C2` — Native ID `0xFFE079C8E451C6C2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFFE079C8E451C6C2`
/// - C++ signature: `Any _0xFFE079C8E451C6C2(int p0, Any p1, int p2)`
#[doc(alias = "_0xFFE079C8E451C6C2")]
#[doc(alias = "N_0xFFE079C8E451C6C2")]
#[inline]
pub fn _0xffe079c8e451c6c2(p0: i32, p1: Any, p2: i32) -> Any {
    invoke(0xFFE079C8E451C6C2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_CAN_EQUIP_ITEM_ON_CATEGORY` — Native ID `0xA88BD51A7A9006D3` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseCanEquipItemOnCategory`
/// - C++ signature: `BOOL _ITEMDATABASE_CAN_EQUIP_ITEM_ON_CATEGORY(int p0, Hash p1, Hash p2, Hash p3)`
#[doc(alias = "_ITEMDATABASE_CAN_EQUIP_ITEM_ON_CATEGORY")]
#[doc(alias = "_ItemdatabaseCanEquipItemOnCategory")]
#[inline]
pub fn _itemdatabase_can_equip_item_on_category(p0: i32, p1: Hash, p2: Hash, p3: Hash) -> bool {
    invoke(0xA88BD51A7A9006D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_CREATE_ITEM_COLLECTION` — Native ID `0x65186BF78E105866` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseCreateItemCollection`
/// - C++ signature: `int _ITEMDATABASE_CREATE_ITEM_COLLECTION(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, int p7, Any p8, int p9, int p10)`
#[doc(alias = "_ITEMDATABASE_CREATE_ITEM_COLLECTION")]
#[doc(alias = "_ItemdatabaseCreateItemCollection")]
#[inline]
pub fn _itemdatabase_create_item_collection(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: i32, p8: Any, p9: i32, p10: i32) -> i32 {
    invoke(0x65186BF78E105866, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
        push_arg(args, &p8);
        push_arg(args, &p9);
        push_arg(args, &p10);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_DOES_ITEM_HAVE_TAG` — Native ID `0xA52A97A900A04A9F` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseDoesItemHaveTag`
/// - C++ signature: `BOOL _ITEMDATABASE_DOES_ITEM_HAVE_TAG(Hash p0, Hash p1, Hash p2)`
#[doc(alias = "_ITEMDATABASE_DOES_ITEM_HAVE_TAG")]
#[doc(alias = "_ItemdatabaseDoesItemHaveTag")]
#[inline]
pub fn _itemdatabase_does_item_have_tag(p0: Hash, p1: Hash, p2: Hash) -> bool {
    invoke(0xA52A97A900A04A9F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_AWARD_ITEM_INFO` — Native ID `0x229BB694EDE2DFFA` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutAwardItemInfo`
/// - C++ signature: `BOOL _ITEMDATABASE_FILLOUT_AWARD_ITEM_INFO(Hash p0, int p1, Any p2, int p3)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_AWARD_ITEM_INFO")]
#[doc(alias = "_ItemdatabaseFilloutAwardItemInfo")]
#[inline]
pub fn _itemdatabase_fillout_award_item_info(p0: Hash, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0x229BB694EDE2DFFA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_AWARD_UNLOCK_FLAG` — Native ID `0x35D6BF6472FD66B7` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutAwardUnlockFlag`
/// - C++ signature: `BOOL _ITEMDATABASE_FILLOUT_AWARD_UNLOCK_FLAG(Hash p0, int p1, Any p2, int p3)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_AWARD_UNLOCK_FLAG")]
#[doc(alias = "_ItemdatabaseFilloutAwardUnlockFlag")]
#[inline]
pub fn _itemdatabase_fillout_award_unlock_flag(p0: Hash, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0x35D6BF6472FD66B7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_BUNDLE_UI_DATA` — Native ID `0xC8D72D9C8B3C4EF6` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutBundleUiData`
/// - C++ signature: `int _ITEMDATABASE_FILLOUT_BUNDLE_UI_DATA(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_BUNDLE_UI_DATA")]
#[doc(alias = "_ItemdatabaseFilloutBundleUiData")]
#[inline]
pub fn _itemdatabase_fillout_bundle_ui_data(p0: Hash, p1: Any, p2: i32) -> i32 {
    invoke(0xC8D72D9C8B3C4EF6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_BUY_AWARD_ACQUIRE_COSTS` — Native ID `0x8985F65D4AD1DF09` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutBuyAwardAcquireCosts`
/// - C++ signature: `BOOL _ITEMDATABASE_FILLOUT_BUY_AWARD_ACQUIRE_COSTS(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_BUY_AWARD_ACQUIRE_COSTS")]
#[doc(alias = "_ItemdatabaseFilloutBuyAwardAcquireCosts")]
#[inline]
pub fn _itemdatabase_fillout_buy_award_acquire_costs(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x8985F65D4AD1DF09, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_BUY_AWARD_UI_DATA` — Native ID `0x319E2840072F6107` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutBuyAwardUiData`
/// - C++ signature: `BOOL _ITEMDATABASE_FILLOUT_BUY_AWARD_UI_DATA(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_BUY_AWARD_UI_DATA")]
#[doc(alias = "_ItemdatabaseFilloutBuyAwardUiData")]
#[inline]
pub fn _itemdatabase_fillout_buy_award_ui_data(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x319E2840072F6107, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_ITEM_EFFECT_IDS` — Native ID `0x23AA44196C86419F` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutItemEffectIds`
/// - C++ signature: `BOOL _ITEMDATABASE_FILLOUT_ITEM_EFFECT_IDS(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_ITEM_EFFECT_IDS")]
#[doc(alias = "_ItemdatabaseFilloutItemEffectIds")]
#[inline]
pub fn _itemdatabase_fillout_item_effect_ids(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x23AA44196C86419F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_FILLOUT_UI_DATA` — Native ID `0x2398539F4790833D` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseFilloutUiData`
/// - C++ signature: `int _ITEMDATABASE_FILLOUT_UI_DATA(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_FILLOUT_UI_DATA")]
#[doc(alias = "_ItemdatabaseFilloutUiData")]
#[inline]
pub fn _itemdatabase_fillout_ui_data(p0: Hash, p1: Any, p2: i32) -> i32 {
    invoke(0x2398539F4790833D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_ACQUIRE_COST` — Native ID `0x985DA88A988D57C3` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetAcquireCost`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_ACQUIRE_COST(Hash p0, int p1, Any p2, int p3, int p4)`
#[doc(alias = "_ITEMDATABASE_GET_ACQUIRE_COST")]
#[doc(alias = "_ItemdatabaseGetAcquireCost")]
#[inline]
pub fn _itemdatabase_get_acquire_cost(p0: Hash, p1: i32, p2: Any, p3: i32, p4: i32) -> bool {
    invoke(0x985DA88A988D57C3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_ACQUIRE_COSTS_COUNT` — Native ID `0x6D2FBEBBFE02252C` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetAcquireCostsCount`
/// - C++ signature: `Hash _ITEMDATABASE_GET_ACQUIRE_COSTS_COUNT(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_ACQUIRE_COSTS_COUNT")]
#[doc(alias = "_ItemdatabaseGetAcquireCostsCount")]
#[inline]
pub fn _itemdatabase_get_acquire_costs_count(p0: i32, p1: Hash) -> Hash {
    invoke(0x6D2FBEBBFE02252C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_AWARD_COST_MODIFIERS` — Native ID `0x5C7B18AA17E2FC87` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetAwardCostModifiers`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_AWARD_COST_MODIFIERS(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_GET_AWARD_COST_MODIFIERS")]
#[doc(alias = "_ItemdatabaseGetAwardCostModifiers")]
#[inline]
pub fn _itemdatabase_get_award_cost_modifiers(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x5C7B18AA17E2FC87, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_AWARD_ITEM_COUNT` — Native ID `0x86A6E89EC0556D75` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetAwardItemCount`
/// - C++ signature: `Hash _ITEMDATABASE_GET_AWARD_ITEM_COUNT(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_AWARD_ITEM_COUNT")]
#[doc(alias = "_ItemdatabaseGetAwardItemCount")]
#[inline]
pub fn _itemdatabase_get_award_item_count(p0: i32, p1: Hash) -> Hash {
    invoke(0x86A6E89EC0556D75, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_AWARD_UNLOCK_FLAG_COUNT` — Native ID `0x386C7DC8B7DD631F` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetAwardUnlockFlagCount`
/// - C++ signature: `Hash _ITEMDATABASE_GET_AWARD_UNLOCK_FLAG_COUNT(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_AWARD_UNLOCK_FLAG_COUNT")]
#[doc(alias = "_ItemdatabaseGetAwardUnlockFlagCount")]
#[inline]
pub fn _itemdatabase_get_award_unlock_flag_count(p0: i32, p1: Hash) -> Hash {
    invoke(0x386C7DC8B7DD631F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_BUNDLE_ACQUIRE_COST` — Native ID `0x40078091C5F49985` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetBundleAcquireCost`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_BUNDLE_ACQUIRE_COST(Hash p0, int p1, Any p2, int p3)`
#[doc(alias = "_ITEMDATABASE_GET_BUNDLE_ACQUIRE_COST")]
#[doc(alias = "_ItemdatabaseGetBundleAcquireCost")]
#[inline]
pub fn _itemdatabase_get_bundle_acquire_cost(p0: Hash, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0x40078091C5F49985, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_BUNDLE_ACQUIRE_COSTS_COUNT` — Native ID `0x96D4162485CA58D5` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetBundleAcquireCostsCount`
/// - C++ signature: `Hash _ITEMDATABASE_GET_BUNDLE_ACQUIRE_COSTS_COUNT(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_BUNDLE_ACQUIRE_COSTS_COUNT")]
#[doc(alias = "_ItemdatabaseGetBundleAcquireCostsCount")]
#[inline]
pub fn _itemdatabase_get_bundle_acquire_costs_count(p0: i32, p1: Hash) -> Hash {
    invoke(0x96D4162485CA58D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_BUNDLE_ID` — Native ID `0xF494897576E5BA69` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetBundleId`
/// - C++ signature: `int _ITEMDATABASE_GET_BUNDLE_ID(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_BUNDLE_ID")]
#[doc(alias = "_ItemdatabaseGetBundleId")]
#[inline]
pub fn _itemdatabase_get_bundle_id(p0: i32, p1: Hash) -> i32 {
    invoke(0xF494897576E5BA69, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_BUNDLE_ITEM_COUNT` — Native ID `0xFEFEA206CCCD96A4` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetBundleItemCount`
/// - C++ signature: `int _ITEMDATABASE_GET_BUNDLE_ITEM_COUNT(int p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_GET_BUNDLE_ITEM_COUNT")]
#[doc(alias = "_ItemdatabaseGetBundleItemCount")]
#[inline]
pub fn _itemdatabase_get_bundle_item_count(p0: i32, p1: Any, p2: i32) -> i32 {
    invoke(0xFEFEA206CCCD96A4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_BUNDLE_ITEM_INFO` — Native ID `0xB49974A8A2B75881` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetBundleItemInfo`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_BUNDLE_ITEM_INFO(int p0, Any p1, int p2, int p3)`
#[doc(alias = "_ITEMDATABASE_GET_BUNDLE_ITEM_INFO")]
#[doc(alias = "_ItemdatabaseGetBundleItemInfo")]
#[inline]
pub fn _itemdatabase_get_bundle_item_info(p0: i32, p1: Any, p2: i32, p3: i32) -> bool {
    invoke(0xB49974A8A2B75881, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_COMPONENT_ITEM` — Native ID `0x8DF3D1BE78AF0965` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetComponentItem`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_COMPONENT_ITEM(int p0, int p1, Any p2)`
#[doc(alias = "_ITEMDATABASE_GET_COMPONENT_ITEM")]
#[doc(alias = "_ItemdatabaseGetComponentItem")]
#[inline]
pub fn _itemdatabase_get_component_item(p0: i32, p1: i32, p2: Any) -> bool {
    invoke(0x8DF3D1BE78AF0965, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_FITS_SLOT_COUNT` — Native ID `0x403064B9D68F2E29` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetFitsSlotCount`
/// - C++ signature: `Hash _ITEMDATABASE_GET_FITS_SLOT_COUNT(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_FITS_SLOT_COUNT")]
#[doc(alias = "_ItemdatabaseGetFitsSlotCount")]
#[inline]
pub fn _itemdatabase_get_fits_slot_count(p0: i32, p1: Hash) -> Hash {
    invoke(0x403064B9D68F2E29, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_FITS_SLOT_INFO` — Native ID `0x9312AD9E88DEF3EB` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetFitsSlotInfo`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_FITS_SLOT_INFO(Hash p0, int p1, Any p2, int p3)`
#[doc(alias = "_ITEMDATABASE_GET_FITS_SLOT_INFO")]
#[doc(alias = "_ItemdatabaseGetFitsSlotInfo")]
#[inline]
pub fn _itemdatabase_get_fits_slot_info(p0: Hash, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0x9312AD9E88DEF3EB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_HAS_SLOT_COUNT` — Native ID `0xA86288EFBB6EAF97` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetHasSlotCount`
/// - C++ signature: `Hash _ITEMDATABASE_GET_HAS_SLOT_COUNT(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_HAS_SLOT_COUNT")]
#[doc(alias = "_ItemdatabaseGetHasSlotCount")]
#[inline]
pub fn _itemdatabase_get_has_slot_count(p0: i32, p1: Hash) -> Hash {
    invoke(0xA86288EFBB6EAF97, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_HAS_SLOT_INFO` — Native ID `0x817C893075642F24` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetHasSlotInfo`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_HAS_SLOT_INFO(Hash p0, int p1, Any p2, int p3)`
#[doc(alias = "_ITEMDATABASE_GET_HAS_SLOT_INFO")]
#[doc(alias = "_ItemdatabaseGetHasSlotInfo")]
#[inline]
pub fn _itemdatabase_get_has_slot_info(p0: Hash, p1: i32, p2: Any, p3: i32) -> bool {
    invoke(0x817C893075642F24, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_ITEM_PATHSET` — Native ID `0xCEE738C70BBAD317` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetItemPathset`
/// - C++ signature: `int _ITEMDATABASE_GET_ITEM_PATHSET(int p0, Hash p1, Hash p2)`
#[doc(alias = "_ITEMDATABASE_GET_ITEM_PATHSET")]
#[doc(alias = "_ItemdatabaseGetItemPathset")]
#[inline]
pub fn _itemdatabase_get_item_pathset(p0: i32, p1: Hash, p2: Hash) -> i32 {
    invoke(0xCEE738C70BBAD317, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_ITEM_PRICE_MODIFIERS` — Native ID `0x8654F3B7B14C8554` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetItemPriceModifiers`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_ITEM_PRICE_MODIFIERS(Hash p0, Any p1, int p2)`
#[doc(alias = "_ITEMDATABASE_GET_ITEM_PRICE_MODIFIERS")]
#[doc(alias = "_ItemdatabaseGetItemPriceModifiers")]
#[inline]
pub fn _itemdatabase_get_item_price_modifiers(p0: Hash, p1: Any, p2: i32) -> bool {
    invoke(0x8654F3B7B14C8554, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_GET_PRIORITY_ACCESS_AWARD` — Native ID `0xB3F7481910DAB0E5` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseGetPriorityAccessAward`
/// - C++ signature: `BOOL _ITEMDATABASE_GET_PRIORITY_ACCESS_AWARD(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_GET_PRIORITY_ACCESS_AWARD")]
#[doc(alias = "_ItemdatabaseGetPriorityAccessAward")]
#[inline]
pub fn _itemdatabase_get_priority_access_award(p0: i32, p1: Hash) -> bool {
    invoke(0xB3F7481910DAB0E5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_IS_BUNDLE_VALID` — Native ID `0x916359D1BCF77ED5` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseIsBundleValid`
/// - C++ signature: `BOOL _ITEMDATABASE_IS_BUNDLE_VALID(Hash p0, int p1)`
#[doc(alias = "_ITEMDATABASE_IS_BUNDLE_VALID")]
#[doc(alias = "_ItemdatabaseIsBundleValid")]
#[inline]
pub fn _itemdatabase_is_bundle_valid(p0: Hash, p1: i32) -> bool {
    invoke(0x916359D1BCF77ED5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_IS_INTRINSIC_ITEM` — Native ID `0x5F9C66A1CC80771C` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseIsIntrinsicItem`
/// - C++ signature: `BOOL _ITEMDATABASE_IS_INTRINSIC_ITEM(int p0, Hash p1)`
#[doc(alias = "_ITEMDATABASE_IS_INTRINSIC_ITEM")]
#[doc(alias = "_ItemdatabaseIsIntrinsicItem")]
#[inline]
pub fn _itemdatabase_is_intrinsic_item(p0: i32, p1: Hash) -> bool {
    invoke(0x5F9C66A1CC80771C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_IS_KEY_VALID` — Native ID `0x77CCC02E92A2AE4E` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseIsKeyValid`
/// - C++ signature: `BOOL _ITEMDATABASE_IS_KEY_VALID(Hash p0, int p1)`
#[doc(alias = "_ITEMDATABASE_IS_KEY_VALID")]
#[doc(alias = "_ItemdatabaseIsKeyValid")]
#[inline]
pub fn _itemdatabase_is_key_valid(p0: Hash, p1: i32) -> bool {
    invoke(0x77CCC02E92A2AE4E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_LOCALIZATION_GET_NUM_LABEL_TYPES` — Native ID `0x76EFB79531395BE1` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseLocalizationGetNumLabelTypes`
/// - C++ signature: `Hash _ITEMDATABASE_LOCALIZATION_GET_NUM_LABEL_TYPES(int p0, int p1)`
#[doc(alias = "_ITEMDATABASE_LOCALIZATION_GET_NUM_LABEL_TYPES")]
#[doc(alias = "_ItemdatabaseLocalizationGetNumLabelTypes")]
#[inline]
pub fn _itemdatabase_localization_get_num_label_types(p0: i32, p1: i32) -> Hash {
    invoke(0x76EFB79531395BE1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_LOCALIZATION_GET_NUM_VALUES` — Native ID `0x5EC11515B677A27D` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseLocalizationGetNumValues`
/// - C++ signature: `Hash _ITEMDATABASE_LOCALIZATION_GET_NUM_VALUES(int p0, int p1, int p2)`
#[doc(alias = "_ITEMDATABASE_LOCALIZATION_GET_NUM_VALUES")]
#[doc(alias = "_ItemdatabaseLocalizationGetNumValues")]
#[inline]
pub fn _itemdatabase_localization_get_num_values(p0: i32, p1: i32, p2: i32) -> Hash {
    invoke(0x5EC11515B677A27D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_LOCALIZATION_GET_TYPE` — Native ID `0x2FF8C2B53540A2BE` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseLocalizationGetType`
/// - C++ signature: `int _ITEMDATABASE_LOCALIZATION_GET_TYPE(int p0, int p1, int p2)`
#[doc(alias = "_ITEMDATABASE_LOCALIZATION_GET_TYPE")]
#[doc(alias = "_ItemdatabaseLocalizationGetType")]
#[inline]
pub fn _itemdatabase_localization_get_type(p0: i32, p1: i32, p2: i32) -> i32 {
    invoke(0x2FF8C2B53540A2BE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_LOCALIZATION_GET_VALUE` — Native ID `0x23129158651A9EF0` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseLocalizationGetValue`
/// - C++ signature: `int _ITEMDATABASE_LOCALIZATION_GET_VALUE(int p0, int p1, Hash p2, int p3)`
#[doc(alias = "_ITEMDATABASE_LOCALIZATION_GET_VALUE")]
#[doc(alias = "_ItemdatabaseLocalizationGetValue")]
#[inline]
pub fn _itemdatabase_localization_get_value(p0: i32, p1: i32, p2: Hash, p3: i32) -> i32 {
    invoke(0x23129158651A9EF0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `ITEMDATABASE::_ITEMDATABASE_RELEASE_ITEM_COLLECTION` — Native ID `0x056CC52134484912` (`guide`).
///
/// - FiveM Lua alias: `_ItemdatabaseReleaseItemCollection`
/// - C++ signature: `BOOL _ITEMDATABASE_RELEASE_ITEM_COLLECTION(int p0)`
#[doc(alias = "_ITEMDATABASE_RELEASE_ITEM_COLLECTION")]
#[doc(alias = "_ItemdatabaseReleaseItemCollection")]
#[inline]
pub fn _itemdatabase_release_item_collection(p0: i32) -> bool {
    invoke(0x056CC52134484912, |args| {
        push_arg(args, &p0);
    })
}
