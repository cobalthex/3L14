use std::fmt::{Debug, Formatter};
use glam::{Mat4, Vec3};
use crate::{Facing, GetFacing, Intersection, Intersects, IsOnOrInside, Plane, Sphere, AABB};
use nab_3l14::utils::ShortTypeName;

#[repr(u8)]
#[derive(Debug)]
pub enum FrustumSide // CuboidSide ?
{
    Left = 0,
    Right = 1,
    Top = 2,
    Bottom = 3,
    Near = 4,
    Far = 5,
}

#[derive(Clone, PartialEq)]
pub struct Frustum
{
    pub planes: [Plane; 6], // ordered according to FrustumSide
}
impl Frustum
{
    pub const NULL: Frustum = Frustum { planes: [Plane::NULL; 6] }; // an invalid frustum acting as a placeholder

    // if input is projection, planes are in view space
    // if view projection, planes are in world space
    // if model view projection, planes are in model space
    #[must_use]
    pub fn from_matrix(col_major_mtx: &Mat4) -> Self
    {
        let rows = col_major_mtx.transpose(); // glam stores in column-major
        let planes =
        [
            // these assume left-handed convention
            Plane::from(rows.w_axis - rows.x_axis).normalized(), // left
            Plane::from(rows.w_axis + rows.x_axis).normalized(), // right
            Plane::from(rows.w_axis - rows.y_axis).normalized(), // top
            Plane::from(rows.w_axis + rows.y_axis).normalized(), // bottom

            // DirectX clip depth is 0..w, so these planes are inward-facing.
            Plane::from(rows.z_axis).normalized(), // near
            Plane::from(rows.w_axis - rows.z_axis).normalized(), // far
        ];
        Self { planes }
    }

    #[inline] #[must_use] pub fn get_side(&self) -> Plane { self.planes[FrustumSide::Near as usize] }

    #[inline] #[must_use] pub fn left(&self) -> Plane { self.planes[FrustumSide::Left as usize] }
    #[inline] #[must_use] pub fn right(&self) -> Plane { self.planes[FrustumSide::Right as usize] }
    #[inline] #[must_use] pub fn top(&self) -> Plane { self.planes[FrustumSide::Top as usize] }
    #[inline] #[must_use] pub fn bottom(&self) -> Plane { self.planes[FrustumSide::Bottom as usize] }
    #[inline] #[must_use] pub fn near(&self) -> Plane { self.planes[FrustumSide::Near as usize] }
    #[inline] #[must_use] pub fn far(&self) -> Plane { self.planes[FrustumSide::Far as usize] }

    #[must_use]
    pub fn get_corners(projected_mtx: &Mat4) -> [Vec3; 8]
    {
        // todo: wrong?
        let mtx = projected_mtx.inverse();
        [
            mtx.transform_vector3(Vec3::new(-1.0, -1.0, -1.0)), // near bottom left
            mtx.transform_vector3(Vec3::new( 1.0, -1.0, -1.0)), // near bottom right
            mtx.transform_vector3(Vec3::new(-1.0,  1.0, -1.0)), // near top left
            mtx.transform_vector3(Vec3::new( 1.0,  1.0, -1.0)), // near top right
            mtx.transform_vector3(Vec3::new(-1.0, -1.0,  1.0)), // far bottom left
            mtx.transform_vector3(Vec3::new( 1.0, -1.0,  1.0)), // far bottom right
            mtx.transform_vector3(Vec3::new(-1.0,  1.0,  1.0)), // far top left
            mtx.transform_vector3(Vec3::new( 1.0,  1.0,  1.0)), // far top right
        ]
    }

    // Test an AABB against all individual planes of this frustum
    // Returns a mask of each plane and how it intersects with the frustum, 0 being inside, 1 being overlapping
    // Returns none if fully outside any of the planes
    // For hierarchical testing, only bits set to 1 need to be futher tested
    #[inline] #[must_use]
    pub fn test_masked(&self, aabb: AABB, mut mask: u8) -> Option<u8>
    {
        // TODO: can test multiple planes at once w/ simd
        for (i, plane) in self.planes.iter().enumerate()
        {
            let testbit = 1 << i;
            if mask & testbit == 0
            {
                continue; // already inside
            }

            let (signed_dist, radius) = aabb.test_plane(*plane);
            if signed_dist + radius < 0.0
            {
                // could probably just return all bits set (top 2 aren't used by mask)
                return None; // outside; cull the subtree
            }
            if signed_dist - radius >= 0.0
            {
                mask &= !testbit; // fully inside, no need to retest
            }
            // else: plane is straddling an edge
        }
        Some(mask)
    }
}
impl Debug for Frustum
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result
    {
        f.debug_struct(Self::short_type_name())
            .field("left", &self.left())
            .field("right", &self.right())
            .field("top", &self.top())
            .field("bottom", &self.bottom())
            .field("near", &self.near())
            .field("far", &self.far())
            .finish()
    }
}
impl Intersects<Vec3> for Frustum
{
    fn get_intersection(&self, other: Vec3) -> Intersection
    {
        // TODO: radar approach (requires knowing camera point)
        // http://www.lighthouse3d.com/tutorials/view-frustum-culling/radar-approach-testing-points/

        let mut inside = true;
        for p in &self.planes
        {
            inside &= !matches!(p.get_facing(other), Facing::Behind);
        }
        match inside
        {
            true => Intersection::Overlapping,
            false => Intersection::None,
        }
    }
}
impl IsOnOrInside<Sphere> for Frustum
{
    fn rhs_is_on_or_inside(&self, other: Sphere) -> bool
    {
        // TODO: simd
        for p in &self.planes
        {
            // Frustum planes point inward.
            let z = p.get_facing(other);
            match z
            {
                Facing::Behind => { return false },
                Facing::On => {},
                Facing::InFront => {},
            }
        }
        true
    }
}

#[cfg(test)]
mod tests
{
    use glam::{Vec3, Vec3A};
    use crate::Angle;
    use super::*;

    #[test]
    fn planes()
    {
        let projection = Mat4::perspective_lh(Angle::PI_OVER_TWO.to_radians(), 1.0, 1.0, 10.0);
        let view = Mat4::look_at_lh(
            Vec3::ZERO,
            Vec3::Z,
            Vec3::Y,
        );
        let view_projection = projection * view;
        let frustum = Frustum::from_matrix(&view_projection);
        let recip_sqrt2 = 1.0 / 2.0_f32.sqrt();

        let expected_planes = [
            Plane::new(Vec3A::new(-recip_sqrt2, 0.0, recip_sqrt2), 0.0),
            Plane::new(Vec3A::new(recip_sqrt2, 0.0, recip_sqrt2), 0.0),
            Plane::new(Vec3A::new(0.0, -recip_sqrt2, recip_sqrt2), 0.0),
            Plane::new(Vec3A::new(0.0, recip_sqrt2, recip_sqrt2), 0.0),
            Plane::new(Vec3A::new(0.0, 0.0, 1.0), -1.0),
            Plane::new(Vec3A::new(0.0, 0.0, -1.0), 10.0),
    ];

        for (i, plane) in frustum.planes.iter().enumerate() {
            let expected = &expected_planes[i];
            assert!(
                plane.normal().abs_diff_eq(expected.normal(), 1e-5),
                "{:?} ({}) plane normal() mismatch: got {:?}, expected {:?}",
                unsafe { std::mem::transmute::<_, FrustumSide>(i as u8) },
                i,
                plane.normal(),
                expected.normal()
            );
            assert!(
                (plane.distance() - expected.distance()).abs() < 1e-5,
                "Plane {} distance() mismatch: got {}, expected {}",
                i,
                plane.distance(),
                expected.distance()
            );
        }
    }

    #[test]
    fn sphere_inside()
    {
        let projection = Mat4::perspective_lh(Angle::PI_OVER_TWO.to_radians(), 16.0 / 9.0, 0.1, 100.0);
        let view = Mat4::look_at_lh(
            Vec3::new(0.0, 0.0, -10.0),
            Vec3::Z,
            Vec3::Y,
        );
        let view_projection = projection * view;
        let frustum = Frustum::from_matrix(&view_projection);

        let sphere = Sphere::new(Vec3::new(0.0, 0.0, 0.0), 1.0);

        println!("{:?}", frustum.planes);
        assert!(frustum.rhs_is_on_or_inside(sphere));
    }

    #[test]
    fn culling_uses_positive_inside_depth_planes()
    {
        let projections = [
            Mat4::perspective_lh(Angle::PI_OVER_TWO.to_radians(), 1.0, 1.0, 10.0),
            Mat4::orthographic_lh(-5.0, 5.0, -5.0, 5.0, 1.0, 10.0),
        ];

        for projection in projections
        {
            for camera_z in [-4.0, 20.0]
            {
                let camera = Vec3::new(0.0, 0.0, camera_z);
                let view = Mat4::look_at_lh(camera, camera + Vec3::Z, Vec3::Y);
                let frustum = Frustum::from_matrix(&(projection * view));
                let inside_center = camera + Vec3::Z * 5.0;
                let inside = AABB::around_point(inside_center, Vec3::splat(0.1));

                assert!(frustum.test_masked(inside, 0b0011_1111).is_some());
                assert_eq!(frustum.get_intersection(inside_center), Intersection::Overlapping);
                assert_eq!(frustum.get_intersection(camera + Vec3::Z * 0.5), Intersection::None);
                assert!(frustum.rhs_is_on_or_inside(Sphere::new(inside_center, 0.1)));

                let before_near = AABB::around_point(camera + Vec3::Z * 0.5, Vec3::splat(0.1));
                let after_far = AABB::around_point(camera + Vec3::Z * 11.0, Vec3::splat(0.1));
                assert_eq!(frustum.test_masked(before_near, 0b0011_1111), None);
                assert_eq!(frustum.test_masked(after_far, 0b0011_1111), None);

                let near_overlap = AABB::around_point(camera + Vec3::Z * 0.9, Vec3::splat(0.2));
                assert!(frustum.test_masked(near_overlap, 0b0011_1111).is_some());
                assert!(frustum.rhs_is_on_or_inside(Sphere::new(camera + Vec3::Z * 0.9, 0.2)));
                assert!(!frustum.rhs_is_on_or_inside(Sphere::new(camera + Vec3::Z * 0.5, 0.1)));
            }
        }
    }

    // TODO: corners
}