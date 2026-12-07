use super::{Swatch, objective::Objective, search::Search};
use crate::next::{
    color::DeltaE,
    math::{DistanceMetric, Vector},
};

/// A method that selects the swatches that best stand for an image.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Selection {
    /// Colors that stand for the salient parts of the image and differ from each other
    /// ([`Representative`]).
    Representative(Representative),
}

impl Default for Selection {
    fn default() -> Self {
        Self::Representative(Representative::default())
    }
}

impl Selection {
    /// Selects the swatches that best stand for all the given swatches.
    ///
    /// # Arguments
    /// * `swatches` - The swatches to select among.
    /// * `saliencies` - The saliency of each swatch, from 0.0 to 1.0, in the same order.
    /// * `count` - The largest number of swatches to select.
    ///
    /// # Returns
    /// The swatches, the largest ratio first, at most `count`, with the ratios adding up to 1.0.
    pub(crate) fn select(
        &self,
        swatches: &[Swatch],
        saliencies: &[f64],
        count: usize,
    ) -> Vec<Swatch> {
        debug_assert_eq!(swatches.len(), saliencies.len());
        match self {
            Self::Representative(representative) => {
                representative.select(swatches, saliencies, count)
            }
        }
    }
}

/// Colors that stand for the salient parts of the image and differ from each other.
///
/// Minimizes the recoloring error weighted by saliency minus the diversity of the colors, the two
/// features that best predicted the color themes people picked in ["Modeling How People Extract
/// Color Themes from Images"](http://vis.stanford.edu/files/2013-ColorThemes-CHI.pdf) (Lin and
/// Hanrahan, CHI 2013).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Representative {
    /// The formula for the difference between colors.
    delta_e: DeltaE,
    /// The method that finds the picks with the lowest cost.
    search: Search,
}

impl Default for Representative {
    fn default() -> Self {
        Self {
            delta_e: DeltaE::Okr2,
            search: Search::default(),
        }
    }
}

impl Representative {
    /// The part of a swatch's importance that does not depend on its saliency.
    const SALIENCY_OFFSET: f64 = 0.25;

    /// How much the spread of the colors counts for each color after the first, 0.3 for 6 colors.
    const DIVERSITY_PER_COLOR: f64 = 0.06;

    /// The smallest importance that a swatch needs to be selected, relative to the largest.
    const ELIGIBLE_RATIO: f64 = 0.02;

    /// Selects the swatches that best stand for all the given swatches.
    ///
    /// # Arguments
    /// * `swatches` - The swatches to select among.
    /// * `saliencies` - The saliency of each swatch, from 0.0 to 1.0, in the same order.
    /// * `count` - The largest number of swatches to select.
    ///
    /// # Returns
    /// The swatches, the largest ratio first, at most `count`, with the ratios adding up to 1.0.
    fn select(&self, swatches: &[Swatch], saliencies: &[f64], count: usize) -> Vec<Swatch> {
        let importances: Vec<f64> = swatches
            .iter()
            .zip(saliencies)
            .map(|(swatch, &saliency)| {
                let saliency_factor = Self::SALIENCY_OFFSET + saliency;
                swatch.ratio() * saliency_factor
            })
            .collect();
        let eligible = Self::find_eligible(&importances);
        let count = count.min(eligible.len());
        if count == 0 {
            return Vec::new();
        }

        let points: Vec<Vector<3>> = swatches
            .iter()
            .map(|swatch| self.delta_e.embed(swatch.color()))
            .collect();
        // Every eligible color fits, so there is nothing to choose between.
        if count == eligible.len() {
            return assign_to_nearest(swatches, &points, &eligible);
        }

        let diversity = Self::DIVERSITY_PER_COLOR * (count - 1) as f64;
        let objective = Objective::of_colors(&importances, &points, &eligible, diversity);
        let picked = self.search.minimize(&objective, count);

        let chosen: Vec<usize> = picked.iter().map(|&position| eligible[position]).collect();
        assign_to_nearest(swatches, &points, &chosen)
    }

    /// Finds the swatches that matter enough to be selected.
    ///
    /// # Arguments
    /// * `importances` - The importance of each swatch.
    ///
    /// # Returns
    /// Their indices in ascending order, at least one if there are any swatches.
    fn find_eligible(importances: &[f64]) -> Vec<usize> {
        let largest = importances.iter().copied().fold(0.0, f64::max);
        let smallest = Self::ELIGIBLE_RATIO * largest;
        importances
            .iter()
            .enumerate()
            .filter_map(|(index, &importance)| (importance >= smallest).then_some(index))
            .collect()
    }
}

/// Assigns every swatch to its nearest chosen color and adds up their ratios.
///
/// # Arguments
/// * `swatches` - The swatches to select among.
/// * `points` - The embedded color of each swatch, in the same order.
/// * `chosen` - The indices of the chosen swatches, at least one.
///
/// # Returns
/// The chosen swatches with their shares of all `swatches`, the largest ratio first. The earlier
/// chosen comes first on a tie.
fn assign_to_nearest(swatches: &[Swatch], points: &[Vector<3>], chosen: &[usize]) -> Vec<Swatch> {
    let mut ratios = vec![0.0; chosen.len()];
    for (swatch, &point) in swatches.iter().zip(points) {
        // A tie goes to the earlier chosen color.
        let mut nearest = 0;
        let mut smallest = f64::INFINITY;
        for (slot, &index) in chosen.iter().enumerate() {
            let distance = point.distance(points[index], DistanceMetric::Euclidean);
            if distance < smallest {
                smallest = distance;
                nearest = slot;
            }
        }
        ratios[nearest] += swatch.ratio();
    }

    let total: f64 = swatches.iter().map(Swatch::ratio).sum();
    let mut assigned: Vec<Swatch> = chosen
        .iter()
        .zip(&ratios)
        .map(|(&index, &ratio)| {
            let swatch = swatches[index];
            Swatch::new(swatch.color(), swatch.position(), ratio / total)
        })
        .collect();
    assigned.sort_by(|first, second| second.ratio().total_cmp(&first.ratio()));
    assigned
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assert_approx_eq,
        next::color::{Color, Oklab},
    };

    /// Creates swatches and their saliencies from colors.
    ///
    /// Each color is (l, a, b, ratio, saliency), with l, a, and b in OKLab.
    fn swatches_of(colors: &[(f64, f64, f64, f64, f64)]) -> (Vec<Swatch>, Vec<f64>) {
        let mut swatches = Vec::with_capacity(colors.len());
        let mut saliencies = Vec::with_capacity(colors.len());
        for &(l, a, b, ratio, saliency) in colors {
            let color = Color::from_oklab(Oklab::new(l, a, b));
            swatches.push(Swatch::new(color, (0, 0), ratio));
            saliencies.push(saliency);
        }
        (swatches, saliencies)
    }

    /// Creates a large gray between a blue and a red of the same ratio.
    fn gray_between(blue_saliency: f64, red_saliency: f64) -> (Vec<Swatch>, Vec<f64>) {
        swatches_of(&[
            (0.5, 0.0, 0.0, 0.6, 0.0),
            (0.5, 0.0, -0.1, 0.2, blue_saliency),
            (0.5, 0.0, 0.1, 0.2, red_saliency),
        ])
    }

    /// Creates a large blue, a similar blue, and two small colors far from both.
    fn similar_blues() -> (Vec<Swatch>, Vec<f64>) {
        swatches_of(&[
            (0.6, 0.0, -0.1, 0.5, 0.5),
            (0.6, 0.0, -0.13, 0.4, 0.5),
            (0.6, 0.1, 0.05, 0.05, 0.5),
            (0.3, -0.08, 0.06, 0.05, 0.5),
        ])
    }

    /// Creates a gray that covers almost the whole image, beside a tiny color.
    fn gray_beside_tiny_color() -> (Vec<Swatch>, Vec<f64>) {
        swatches_of(&[(0.5, 0.0, 0.0, 0.999, 0.5), (0.9, 0.1, 0.1, 0.001, 0.5)])
    }

    /// Reads the b value of each swatch.
    fn read_b(swatches: &[Swatch]) -> Vec<f64> {
        swatches
            .iter()
            .map(|swatch| swatch.color().to_oklab().b)
            .collect()
    }

    #[test]
    fn test_select_prefers_salient_color() {
        // Arrange
        let (swatches, saliencies) = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 2);

        // Assert
        assert_eq!(read_b(&actual), [0.0, 0.1]);
    }

    #[test]
    fn test_select_skips_similar_color() {
        // Arrange
        let (swatches, saliencies) = similar_blues();

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 3);

        // Assert
        assert!(!read_b(&actual).contains(&-0.13));
    }

    #[test]
    fn test_select_skips_color_under_eligible_ratio() {
        // Arrange
        let (swatches, saliencies) = gray_beside_tiny_color();

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 2);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_select_counts_ratio_of_skipped_color() {
        // Arrange
        let (swatches, saliencies) = gray_beside_tiny_color();

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 2);

        // Assert
        assert_approx_eq!(actual[0].ratio(), 1.0);
    }

    #[test]
    fn test_select_assigns_ratios_by_nearest_color() {
        // Arrange: the blue is nearer the gray than the red.
        let (swatches, saliencies) = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 2);

        // Assert
        assert_approx_eq!(actual[0].ratio(), 0.8);
        assert_approx_eq!(actual[1].ratio(), 0.2);
    }

    #[test]
    fn test_select_scales_ratios_by_total() {
        // Arrange: the ratios add up to 0.4, as for swatches left after filtering.
        let (swatches, saliencies) =
            swatches_of(&[(0.5, 0.0, 0.0, 0.3, 0.5), (0.9, 0.0, 0.0, 0.1, 0.5)]);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 2);

        // Assert
        assert_eq!(actual.len(), 2);
        assert_approx_eq!(actual[0].ratio(), 0.75);
        assert_approx_eq!(actual[1].ratio(), 0.25);
    }

    #[test]
    fn test_select_keeps_position_of_chosen_color() {
        // Arrange
        let swatches = [Swatch::new(Color::BLACK, (3, 4), 1.0)];

        // Act
        let actual = Selection::default().select(&swatches, &[0.5], 1);

        // Assert
        assert_eq!(actual[0].position(), (3, 4));
    }

    #[test]
    fn test_select_ratios_sum_to_one() {
        // Arrange
        let (swatches, saliencies) = similar_blues();

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 3);

        // Assert
        let total: f64 = actual.iter().map(|swatch| swatch.ratio()).sum();
        assert_approx_eq!(total, 1.0);
    }

    #[test]
    fn test_select_orders_swatches_by_ratio() {
        // Arrange: the salient gray is picked first but stands for less of the image.
        let (swatches, saliencies) =
            swatches_of(&[(0.5, 0.0, 0.0, 0.4, 1.0), (0.5, 0.1, 0.0, 0.6, 0.0)]);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 2);

        // Assert
        assert_eq!(actual[0].color().to_oklab().a, 0.1);
    }

    #[test]
    fn test_select_fewer_colors_than_count() {
        // Arrange
        let (swatches, saliencies) = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 6);

        // Assert
        assert_eq!(actual.len(), 3);
    }

    #[test]
    fn test_select_many_small_colors() {
        // Arrange: each color is far below 1% of the image.
        let colors: Vec<_> = (0..300)
            .map(|index| {
                let lightness = 0.2 + 0.6 * index as f64 / 299.0;
                (lightness, 0.0, 0.0, 1.0 / 300.0, 0.5)
            })
            .collect();
        let (swatches, saliencies) = swatches_of(&colors);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 4);

        // Assert
        assert_eq!(actual.len(), 4);
    }

    #[test]
    fn test_select_counts_ineligible_colors_in_error() {
        // Arrange: light colors under the eligible ratio together cover more than the white.
        let mut colors = vec![(0.0, 0.0, 0.0, 0.3, 0.5), (1.0, 0.0, 0.0, 0.2, 0.5)];
        for index in 0..40 {
            let b = -0.02 + 0.04 * f64::from(index) / 39.0;
            colors.push((0.95, 0.0, b, 0.005, 0.5));
        }
        let (swatches, saliencies) = swatches_of(&colors);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 1);

        // Assert
        assert_eq!(actual[0].color().to_oklab().l, 1.0);
    }

    #[test]
    fn test_select_zero_count() {
        // Arrange
        let (swatches, saliencies) = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&swatches, &saliencies, 0);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    fn test_select_empty() {
        // Act
        let actual = Selection::default().select(&[], &[], 6);

        // Assert
        assert!(actual.is_empty());
    }
}
