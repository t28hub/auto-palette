use super::{Swatch, objective::Objective, search::Search};
use crate::next::{
    candidate::Candidate,
    color::DeltaE,
    math::{DistanceMetric, Vector},
};

/// A method that selects the colors of a palette from the candidates.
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
    /// Selects the colors of a palette from the candidates.
    ///
    /// # Arguments
    /// * `candidates` - The candidates of an image.
    /// * `count` - The largest number of colors to select.
    ///
    /// # Returns
    /// The swatches, the largest ratio first, at most `count`.
    pub(crate) fn select(&self, candidates: &[Candidate], count: usize) -> Vec<Swatch> {
        match self {
            Self::Representative(representative) => representative.select(candidates, count),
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
    /// The part of a candidate's importance that does not depend on its saliency.
    const SALIENCY_OFFSET: f64 = 0.25;

    /// How much the spread of the colors counts for each color after the first, 0.3 for 6 colors.
    const DIVERSITY_PER_COLOR: f64 = 0.06;

    /// The smallest importance that a candidate needs to be selected, relative to the largest.
    const ELIGIBLE_RATIO: f64 = 0.02;

    /// Selects the colors of a palette from the candidates.
    ///
    /// # Arguments
    /// * `candidates` - The candidates of an image.
    /// * `count` - The largest number of colors to select.
    ///
    /// # Returns
    /// The swatches, the largest ratio first, at most `count`.
    fn select(&self, candidates: &[Candidate], count: usize) -> Vec<Swatch> {
        let importances: Vec<f64> = candidates
            .iter()
            .map(|candidate| {
                let saliency_factor = Self::SALIENCY_OFFSET + candidate.saliency();
                candidate.weight() * saliency_factor
            })
            .collect();
        let eligible = Self::find_eligible(&importances);
        let count = count.min(eligible.len());
        if count == 0 {
            return Vec::new();
        }

        let points: Vec<Vector<3>> = candidates
            .iter()
            .map(|candidate| self.delta_e.embed(candidate.color()))
            .collect();
        let diversity = Self::DIVERSITY_PER_COLOR * (count - 1) as f64;
        let objective = Objective::of_candidates(&importances, &points, &eligible, diversity);
        let picked = self.search.minimize(&objective, count);

        let chosen: Vec<usize> = picked.iter().map(|&position| eligible[position]).collect();
        assign_ratios(candidates, &points, &chosen)
    }

    /// Finds the candidates that matter enough to be selected.
    ///
    /// # Arguments
    /// * `importances` - The importance of each candidate.
    ///
    /// # Returns
    /// Their indices in ascending order, at least one if there are any candidates.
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

/// Assigns every candidate to its nearest chosen color and turns the weights into ratios.
///
/// # Arguments
/// * `candidates` - The candidates of an image.
/// * `points` - The embedded color of each candidate, in the same order.
/// * `chosen` - The indices of the chosen candidates, at least one.
///
/// # Returns
/// The swatches of the chosen candidates, the largest ratio first and the earlier chosen first on
/// a tie.
fn assign_ratios(candidates: &[Candidate], points: &[Vector<3>], chosen: &[usize]) -> Vec<Swatch> {
    let total: f64 = candidates.iter().map(|candidate| candidate.weight()).sum();
    let mut weights = vec![0.0; chosen.len()];
    for (candidate, &point) in candidates.iter().zip(points) {
        // A tie goes to the earlier chosen color.
        let mut nearest = 0;
        let mut smallest = f64::INFINITY;
        for (slot, &index) in chosen.iter().enumerate() {
            let distance = DistanceMetric::Euclidean.measure(point, points[index]);
            if distance < smallest {
                smallest = distance;
                nearest = slot;
            }
        }
        weights[nearest] += candidate.weight();
    }

    let mut swatches: Vec<Swatch> = chosen
        .iter()
        .zip(&weights)
        .map(|(&index, &weight)| Swatch {
            color: candidates[index].color(),
            ratio: weight / total,
        })
        .collect();
    swatches.sort_by(|first, second| second.ratio.total_cmp(&first.ratio));
    swatches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assert_approx_eq,
        next::color::{Color, Oklab},
    };

    /// Creates a candidate of a color in OKLab.
    fn candidate(l: f64, a: f64, b: f64, weight: f64, saliency: f64) -> Candidate {
        Candidate::new(
            Color::from_oklab(Oklab::new(l, a, b)),
            (0, 0),
            weight,
            saliency,
        )
    }

    /// Creates a large gray between a blue and a red of the same weight.
    fn gray_between(blue_saliency: f64, red_saliency: f64) -> [Candidate; 3] {
        [
            candidate(0.5, 0.0, 0.0, 0.6, 0.0),
            candidate(0.5, 0.0, -0.1, 0.2, blue_saliency),
            candidate(0.5, 0.0, 0.1, 0.2, red_saliency),
        ]
    }

    /// Creates a large blue, a similar blue, and two small colors far from both.
    fn similar_blues() -> [Candidate; 4] {
        [
            candidate(0.6, 0.0, -0.1, 0.5, 0.5),
            candidate(0.6, 0.0, -0.13, 0.4, 0.5),
            candidate(0.6, 0.1, 0.05, 0.05, 0.5),
            candidate(0.3, -0.08, 0.06, 0.05, 0.5),
        ]
    }

    /// Creates a gray that covers almost the whole image, beside a tiny color.
    fn gray_beside_tiny_color() -> [Candidate; 2] {
        [
            candidate(0.5, 0.0, 0.0, 0.999, 0.5),
            candidate(0.9, 0.1, 0.1, 0.001, 0.5),
        ]
    }

    /// Reads the b value of each swatch.
    fn read_b(swatches: &[Swatch]) -> Vec<f64> {
        swatches
            .iter()
            .map(|swatch| swatch.color.to_oklab().b)
            .collect()
    }

    #[test]
    fn test_select_prefers_salient_candidate() {
        // Arrange
        let candidates = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&candidates, 2);

        // Assert
        assert_eq!(read_b(&actual), [0.0, 0.1]);
    }

    #[test]
    fn test_select_skips_similar_candidate() {
        // Arrange
        let candidates = similar_blues();

        // Act
        let actual = Selection::default().select(&candidates, 3);

        // Assert
        assert!(!read_b(&actual).contains(&-0.13));
    }

    #[test]
    fn test_select_skips_candidate_under_eligible_ratio() {
        // Arrange
        let candidates = gray_beside_tiny_color();

        // Act
        let actual = Selection::default().select(&candidates, 2);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_select_counts_weight_of_skipped_candidate() {
        // Arrange
        let candidates = gray_beside_tiny_color();

        // Act
        let actual = Selection::default().select(&candidates, 2);

        // Assert
        assert_approx_eq!(actual[0].ratio, 1.0);
    }

    #[test]
    fn test_select_assigns_ratios_by_nearest_color() {
        // Arrange: the blue is nearer the gray than the red.
        let candidates = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&candidates, 2);

        // Assert
        assert_approx_eq!(actual[0].ratio, 0.8);
        assert_approx_eq!(actual[1].ratio, 0.2);
    }

    #[test]
    fn test_select_ratios_sum_to_one() {
        // Arrange
        let candidates = similar_blues();

        // Act
        let actual = Selection::default().select(&candidates, 3);

        // Assert
        let total: f64 = actual.iter().map(|swatch| swatch.ratio).sum();
        assert_approx_eq!(total, 1.0);
    }

    #[test]
    fn test_select_orders_swatches_by_ratio() {
        // Arrange: the salient gray is picked first but stands for less of the image.
        let candidates = [
            candidate(0.5, 0.0, 0.0, 0.4, 1.0),
            candidate(0.5, 0.1, 0.0, 0.6, 0.0),
        ];

        // Act
        let actual = Selection::default().select(&candidates, 2);

        // Assert
        assert_eq!(actual[0].color.to_oklab().a, 0.1);
    }

    #[test]
    fn test_select_fewer_candidates_than_count() {
        // Arrange
        let candidates = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&candidates, 6);

        // Assert
        assert_eq!(actual.len(), 3);
    }

    #[test]
    fn test_select_many_small_candidates() {
        // Arrange: each candidate is far below 1% of the image.
        let candidates: Vec<Candidate> = (0..300)
            .map(|index| {
                let lightness = 0.2 + 0.6 * index as f64 / 299.0;
                candidate(lightness, 0.0, 0.0, 1.0 / 300.0, 0.5)
            })
            .collect();

        // Act
        let actual = Selection::default().select(&candidates, 4);

        // Assert
        assert_eq!(actual.len(), 4);
    }

    #[test]
    fn test_select_counts_ineligible_candidates_in_error() {
        // Arrange: light colors under the eligible ratio together cover more than the white.
        let mut candidates = vec![
            candidate(0.0, 0.0, 0.0, 0.3, 0.5),
            candidate(1.0, 0.0, 0.0, 0.2, 0.5),
        ];
        for index in 0..40 {
            let b = -0.02 + 0.04 * f64::from(index) / 39.0;
            candidates.push(candidate(0.95, 0.0, b, 0.005, 0.5));
        }

        // Act
        let actual = Selection::default().select(&candidates, 1);

        // Assert
        assert_eq!(actual[0].color.to_oklab().l, 1.0);
    }

    #[test]
    fn test_select_zero_count() {
        // Arrange
        let candidates = gray_between(0.0, 1.0);

        // Act
        let actual = Selection::default().select(&candidates, 0);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    fn test_select_empty() {
        // Act
        let actual = Selection::default().select(&[], 6);

        // Assert
        assert!(actual.is_empty());
    }
}
