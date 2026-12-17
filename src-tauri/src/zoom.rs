//! Zoom level of the Slack webview.

/// Zoom factor at 100 %.
pub(crate) const DEFAULT_ZOOM: f64 = 1.0;

/// Smallest zoom factor that the View menu reaches.
pub(crate) const MIN_ZOOM: f64 = 0.5;

/// Largest zoom factor that the View menu reaches.
pub(crate) const MAX_ZOOM: f64 = 3.0;

/// Change of the zoom factor per Zoom In or Zoom Out.
pub(crate) const ZOOM_STEP: f64 = 0.1;

/// Precision of stored zoom factors: two decimal places avoid drift such as `1.2000000000000002`.
const ZOOM_PRECISION: f64 = 100.0;

/// A zoom factor within [`MIN_ZOOM`] and [`MAX_ZOOM`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Zoom(f64);

impl Zoom {
    /// Creates a zoom factor. Clamps it to the supported range and maps non-finite values to
    /// [`DEFAULT_ZOOM`].
    pub(crate) fn new(factor: f64) -> Self {
        if factor.is_finite() {
            let rounded = (factor * ZOOM_PRECISION).round() / ZOOM_PRECISION;
            Self(rounded.clamp(MIN_ZOOM, MAX_ZOOM))
        } else {
            Self(DEFAULT_ZOOM)
        }
    }

    /// The zoom factor.
    pub(crate) const fn factor(self) -> f64 {
        self.0
    }

    /// The next larger zoom factor.
    #[must_use]
    pub(crate) fn zoom_in(self) -> Self {
        Self::new(self.0 + ZOOM_STEP)
    }

    /// The next smaller zoom factor.
    #[must_use]
    pub(crate) fn zoom_out(self) -> Self {
        Self::new(self.0 - ZOOM_STEP)
    }
}

impl Default for Zoom {
    fn default() -> Self {
        Self(DEFAULT_ZOOM)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_clamps_to_the_supported_range() {
        assert!((Zoom::new(0.1).factor() - MIN_ZOOM).abs() < f64::EPSILON);
        assert!((Zoom::new(9.0).factor() - MAX_ZOOM).abs() < f64::EPSILON);
    }

    #[test]
    fn new_maps_non_finite_values_to_the_default() {
        assert_eq!(Zoom::new(f64::NAN), Zoom::default());
        assert_eq!(Zoom::new(f64::INFINITY), Zoom::default());
    }

    #[test]
    fn zoom_in_and_out_step_without_drift() {
        let zoomed = Zoom::default().zoom_in().zoom_in().zoom_out();
        assert_eq!(zoomed, Zoom::new(1.1));
        assert!((zoomed.factor() - 1.1).abs() < f64::EPSILON);
    }

    #[test]
    fn zoom_stops_at_the_limits() {
        assert_eq!(Zoom::new(MAX_ZOOM).zoom_in(), Zoom::new(MAX_ZOOM));
        assert_eq!(Zoom::new(MIN_ZOOM).zoom_out(), Zoom::new(MIN_ZOOM));
    }
}
