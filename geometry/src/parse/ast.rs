use crate::{
    ambient_space::AffineSpace,
    boolean_operations::{Difference, Intersect, Union},
    minkowski_sum::MinkowskiSum,
    partial_simplicial_complex::PartialSimplicialComplex,
    simplex_collection::{InteriorOrBoundarySimplexCollection, LabelledSimplexCollection},
    vector::Vector,
};
use algebraeon_structures::{MetaType, Rational, RationalCanonicalStructure};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sign {
    Negative,
    Positive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedValue {
    pub sign: Sign,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    pub coordinates: Vec<SignedValue>,
}

impl Point {
    fn dimension(&self) -> usize {
        self.coordinates.len()
    }

    fn to_vector(
        &self,
        space: &AffineSpace<RationalCanonicalStructure>,
    ) -> Vector<RationalCanonicalStructure> {
        space.vector(self.coordinates.iter().map(|ast_value| {
            let mut value = Rational::from_str(&ast_value.value).unwrap();
            match ast_value.sign {
                Sign::Negative => value = -value,
                Sign::Positive => {}
            }
            value
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeExpression {
    Union(Box<ShapeExpression>, Box<ShapeExpression>),
    Intersect(Box<ShapeExpression>, Box<ShapeExpression>),
    MinkowskiSum(Box<ShapeExpression>, Box<ShapeExpression>),
    Difference(Box<ShapeExpression>, Box<ShapeExpression>),
    Point(Point),
    ConvexHull(Vec<Point>),
    ConvexHullInterior(Vec<Point>),
    ConvexHullBoundary(Vec<Point>),
    Lines(Vec<Point>),
    Loop(Vec<Point>),
    Polygon(Vec<Point>),
    PolygonInterior(Vec<Point>),
}

impl ShapeExpression {
    // Empty point lists impose no constraint on the ambient dimension.
    fn dimension(&self) -> Result<Option<usize>, ()> {
        let merge = |a, b| match (a, b) {
            (Some(x), Some(y)) if x != y => Err(()),
            _ => Ok(a.or(b)),
        };
        match self {
            Self::Union(left, right)
            | Self::Intersect(left, right)
            | Self::MinkowskiSum(left, right)
            | Self::Difference(left, right) => merge(left.dimension()?, right.dimension()?),
            Self::Point(point) => Ok(Some(point.dimension())),
            Self::ConvexHull(points)
            | Self::ConvexHullInterior(points)
            | Self::ConvexHullBoundary(points)
            | Self::Lines(points)
            | Self::Loop(points)
            | Self::Polygon(points)
            | Self::PolygonInterior(points) => points
                .iter()
                .try_fold(None, |dim, point| merge(dim, Some(point.dimension()))),
        }
    }

    fn to_partial_simplicial_complex(
        &self,
        space: &AffineSpace<RationalCanonicalStructure>,
    ) -> PartialSimplicialComplex<RationalCanonicalStructure> {
        match self {
            ShapeExpression::Union(left, right) => left
                .to_partial_simplicial_complex(space)
                .union(&right.to_partial_simplicial_complex(space)),
            ShapeExpression::Intersect(left, right) => left
                .to_partial_simplicial_complex(space)
                .intersect(&right.to_partial_simplicial_complex(space)),
            ShapeExpression::MinkowskiSum(left, right) => left
                .to_partial_simplicial_complex(space)
                .minkowski_sum(&right.to_partial_simplicial_complex(space)),
            ShapeExpression::Difference(left, right) => left
                .to_partial_simplicial_complex(space)
                .difference(&right.to_partial_simplicial_complex(space)),
            ShapeExpression::Point(point) => space
                .convex_hull(vec![point.to_vector(space)])
                .to_simplicial_complex()
                .into_forget_labels()
                .into_partial_simplicial_complex(),
            ShapeExpression::ConvexHull(points) => space
                .convex_hull(points.iter().map(|pt| pt.to_vector(space)).collect())
                .to_simplicial_complex()
                .into_forget_labels()
                .into_partial_simplicial_complex(),
            ShapeExpression::ConvexHullInterior(points) => space
                .convex_hull(points.iter().map(|pt| pt.to_vector(space)).collect())
                .to_simplicial_complex()
                .interior()
                .into_partial_simplicial_complex(),
            ShapeExpression::ConvexHullBoundary(points) => space
                .convex_hull(points.iter().map(|pt| pt.to_vector(space)).collect())
                .to_simplicial_complex()
                .boundary()
                .into_partial_simplicial_complex(),
            ShapeExpression::Lines(points) => {
                let mut shape = space.empty_subset().into_partial_simplicial_complex();
                for pair in points.windows(2) {
                    let p0 = pair[0].to_vector(space);
                    let p1 = pair[1].to_vector(space);
                    shape = shape.union(
                        &space
                            .convex_hull(vec![p0, p1])
                            .to_simplicial_complex()
                            .into_forget_labels(),
                    );
                }
                shape
            }
            ShapeExpression::Loop(points) => {
                let mut shape = space.empty_subset().into_partial_simplicial_complex();
                let n = points.len();
                for i in 0..n {
                    let p0 = points[i].to_vector(space);
                    let p1 = points[(i + 1) % n].to_vector(space);
                    shape = shape.union(
                        &space
                            .convex_hull(vec![p0, p1])
                            .to_simplicial_complex()
                            .into_forget_labels(),
                    );
                }
                shape
            }
            ShapeExpression::Polygon(points) => ShapeExpression::PolygonInterior(points.clone())
                .to_partial_simplicial_complex(space)
                .union(&ShapeExpression::Loop(points.clone()).to_partial_simplicial_complex(space)),
            ShapeExpression::PolygonInterior(points) => {
                assert_eq!(space.linear_dimension(), Some(2));

                let mut shape = space.empty_subset().into_partial_simplicial_complex();

                if points.is_empty() {
                    shape
                } else {
                    let root = space.origin().unwrap();
                    let n = points.len();

                    for i in 0..n {
                        let p0 = points[i].to_vector(space);
                        let p1 = points[(i + 1) % n].to_vector(space);
                        let part = space
                            .convex_hull(vec![root.clone(), p0, p1])
                            .to_simplicial_complex()
                            .interior();
                        shape = shape.difference(&part).union(&part.difference(&shape));
                    }

                    PartialSimplicialComplex::new_unchecked(
                        space,
                        shape
                            .simplexes()
                            .into_iter()
                            .filter(|spx| spx.n() == 3)
                            .cloned()
                            .collect(),
                    )
                    .closure()
                    .interior()
                }
            }
        }
    }

    pub fn to_partial_simplicial_complex_root(
        &self,
    ) -> PartialSimplicialComplex<RationalCanonicalStructure> {
        let n = self
            .dimension()
            .unwrap()
            .expect("No ambient dimension specified");
        let space = AffineSpace::new_linear(Rational::structure(), n);
        self.to_partial_simplicial_complex(&space)
    }
}
