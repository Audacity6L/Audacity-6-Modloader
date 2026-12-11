//! GTA VI `SHAPETEST` native functions (11 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `SHAPETEST::GET_SHAPE_TEST_RESULT` — Native ID `0xAEF704E212175383` (`corroborated`).
///
/// - FiveM Lua alias: `GetShapeTestResult`
/// - C++ signature: `Hash GET_SHAPE_TEST_RESULT(int p0, Any p1, Any p2, Any p3, Any p4, BOOL p5)`
#[doc(alias = "GET_SHAPE_TEST_RESULT")]
#[doc(alias = "GetShapeTestResult")]
#[inline]
pub fn get_shape_test_result(p0: i32, p1: Any, p2: Any, p3: Any, p4: Any, p5: bool) -> Hash {
    invoke(0xAEF704E212175383, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `SHAPETEST::START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE` — Native ID `0x5CE1AA79C886F927` (`corroborated`).
///
/// - FiveM Lua alias: `StartExpensiveSynchronousShapeTestLosProbe`
/// - C++ signature: `int START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE(Vector3 p0, Vector3 p1, int p2, Entity p3, int p4)`
#[doc(alias = "START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE")]
#[doc(alias = "StartExpensiveSynchronousShapeTestLosProbe")]
#[inline]
pub fn start_expensive_synchronous_shape_test_los_probe(p0: Vector3, p1: Vector3, p2: i32, p3: Entity, p4: i32) -> i32 {
    invoke(0x5CE1AA79C886F927, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `SHAPETEST::START_SHAPE_TEST_BOX` — Native ID `0x3BBFE2E701B99E9D` (`corroborated`).
///
/// - FiveM Lua alias: `StartShapeTestBox`
/// - C++ signature: `int START_SHAPE_TEST_BOX(Vector3 p0, Vector3 p1, Vector3 p2, int p3, int p4, Entity p5, int p6)`
#[doc(alias = "START_SHAPE_TEST_BOX")]
#[doc(alias = "StartShapeTestBox")]
#[inline]
pub fn start_shape_test_box(p0: Vector3, p1: Vector3, p2: Vector3, p3: i32, p4: i32, p5: Entity, p6: i32) -> i32 {
    invoke(0x3BBFE2E701B99E9D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `SHAPETEST::START_SHAPE_TEST_CAPSULE` — Native ID `0x7075537FD7A862E4` (`corroborated`).
///
/// - FiveM Lua alias: `StartShapeTestCapsule`
/// - C++ signature: `int START_SHAPE_TEST_CAPSULE(Vector3 p0, Vector3 p1, float p2, int p3, Entity p4, int p5)`
#[doc(alias = "START_SHAPE_TEST_CAPSULE")]
#[doc(alias = "StartShapeTestCapsule")]
#[inline]
pub fn start_shape_test_capsule(p0: Vector3, p1: Vector3, p2: f32, p3: i32, p4: Entity, p5: i32) -> i32 {
    invoke(0x7075537FD7A862E4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `SHAPETEST::START_SHAPE_TEST_LOS_PROBE` — Native ID `0xC22B06F181160A27` (`corroborated`).
///
/// - FiveM Lua alias: `StartShapeTestLosProbe`
/// - C++ signature: `int START_SHAPE_TEST_LOS_PROBE(Vector3 p0, Vector3 p1, int p2, Entity p3, int p4)`
#[doc(alias = "START_SHAPE_TEST_LOS_PROBE")]
#[doc(alias = "StartShapeTestLosProbe")]
#[inline]
pub fn start_shape_test_los_probe(p0: Vector3, p1: Vector3, p2: i32, p3: Entity, p4: i32) -> i32 {
    invoke(0xC22B06F181160A27, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `SHAPETEST::START_SHAPE_TEST_SWEPT_SPHERE` — Native ID `0xF608CDCF55A4837C` (`corroborated`).
///
/// - FiveM Lua alias: `StartShapeTestSweptSphere`
/// - C++ signature: `int START_SHAPE_TEST_SWEPT_SPHERE(Vector3 p0, Vector3 p1, float p2, int p3, Entity p4, int p5)`
#[doc(alias = "START_SHAPE_TEST_SWEPT_SPHERE")]
#[doc(alias = "StartShapeTestSweptSphere")]
#[inline]
pub fn start_shape_test_swept_sphere(p0: Vector3, p1: Vector3, p2: f32, p3: i32, p4: Entity, p5: i32) -> i32 {
    invoke(0xF608CDCF55A4837C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `SHAPETEST::_0x0D8AD85198086247` — Native ID `0x0D8AD85198086247` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0D8AD85198086247`
/// - C++ signature: `void _0x0D8AD85198086247(Any p0)`
#[doc(alias = "_0x0D8AD85198086247")]
#[doc(alias = "N_0x0D8AD85198086247")]
#[inline]
pub fn _0x0d8ad85198086247(p0: Any) {
    invoke(0x0D8AD85198086247, |args| {
        push_arg(args, &p0);
    })
}

/// `SHAPETEST::_0x418326E5C44A0CB2` — Native ID `0x418326E5C44A0CB2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x418326E5C44A0CB2`
/// - C++ signature: `void _0x418326E5C44A0CB2(Any p0)`
#[doc(alias = "_0x418326E5C44A0CB2")]
#[doc(alias = "N_0x418326E5C44A0CB2")]
#[inline]
pub fn _0x418326e5c44a0cb2(p0: Any) {
    invoke(0x418326E5C44A0CB2, |args| {
        push_arg(args, &p0);
    })
}

/// `SHAPETEST::_0x4FE0642E29F94E2F` — Native ID `0x4FE0642E29F94E2F` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x4FE0642E29F94E2F`
/// - C++ signature: `void _0x4FE0642E29F94E2F(Any p0)`
#[doc(alias = "_0x4FE0642E29F94E2F")]
#[doc(alias = "N_0x4FE0642E29F94E2F")]
#[inline]
pub fn _0x4fe0642e29f94e2f(p0: Any) {
    invoke(0x4FE0642E29F94E2F, |args| {
        push_arg(args, &p0);
    })
}

/// `SHAPETEST::_0x50842C300C43409C` — Native ID `0x50842C300C43409C` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x50842C300C43409C`
/// - C++ signature: `int _0x50842C300C43409C(Vector3 p0, Vector3 p1, Vector3 p2, Any p3, int p4, int p5, int p6)`
#[doc(alias = "_0x50842C300C43409C")]
#[doc(alias = "N_0x50842C300C43409C")]
#[inline]
pub fn _0x50842c300c43409c(p0: Vector3, p1: Vector3, p2: Vector3, p3: Any, p4: i32, p5: i32, p6: i32) -> i32 {
    invoke(0x50842C300C43409C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `SHAPETEST::_0x805795B80008F164` — Native ID `0x805795B80008F164` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x805795B80008F164`
/// - C++ signature: `void _0x805795B80008F164(Entity p0, int p1)`
#[doc(alias = "_0x805795B80008F164")]
#[doc(alias = "N_0x805795B80008F164")]
#[inline]
pub fn _0x805795b80008f164(p0: Entity, p1: i32) {
    invoke(0x805795B80008F164, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
