//! Proof-of-Gesture (PoG) module
//! Verifies human presence through gesture analysis

use serde::{Deserialize, Serialize};

/// Gesture verification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoGResult {
    pub is_valid: bool,
    pub confidence_score: f32,
    pub gesture_hash: Vec<u8>,
    pub verification_time: i64,
    pub failure_reason: String,
}

/// Gesture data from mobile sensors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GestureInput {
    pub trajectory_x: Vec<f32>,
    pub trajectory_y: Vec<f32>,
    pub accelerometer_x: Vec<f32>,
    pub accelerometer_y: Vec<f32>,
    pub accelerometer_z: Vec<f32>,
    pub gyroscope_x: Vec<f32>,
    pub gyroscope_y: Vec<f32>,
    pub gyroscope_z: Vec<f32>,
    pub start_time: i64,
    pub end_time: i64,
}

impl GestureInput {
    /// Create gesture input from serialized data
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(data).map_err(|e| format!("Deserialization error: {}", e))
    }
    
    /// Serialize gesture input to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| format!("Serialization error: {}", e))
    }
    
    /// Get duration in milliseconds
    pub fn duration_ms(&self) -> i64 {
        self.end_time - self.start_time
    }
    
    /// Get number of sample points
    pub fn sample_count(&self) -> usize {
        self.trajectory_x.len()
    }
}

/// Proof-of-Gesture verifier
pub struct ProofOfGesture {
    min_confidence: f32,
}

impl ProofOfGesture {
    /// Create new PoG verifier with minimum confidence threshold
    pub fn new(min_confidence: f32) -> Self {
        Self { min_confidence }
    }
    
    /// Verify a gesture and return result
    pub fn verify(&self, gesture_data: &[u8]) -> Option<PoGResult> {
        let start_time = std::time::Instant::now();
        
        // Parse gesture data
        let gesture = match GestureInput::from_bytes(gesture_data) {
            Ok(g) => g,
            Err(e) => {
                return Some(PoGResult {
                    is_valid: false,
                    confidence_score: 0.0,
                    gesture_hash: vec![],
                    verification_time: 0,
                    failure_reason: format!("Failed to parse gesture data: {}", e),
                });
            }
        };
        
        // Validate gesture parameters
        if let Some(reason) = self.validate_gesture(&gesture) {
            let elapsed = start_time.elapsed().as_millis() as i64;
            return Some(PoGResult {
                is_valid: false,
                confidence_score: 0.0,
                gesture_hash: vec![],
                verification_time: elapsed,
                failure_reason: reason,
            });
        }
        
        // Analyze gesture for humanness
        let (is_human, confidence) = self.analyze_humanness(&gesture);
        
        // Calculate gesture hash
        let gesture_hash = crate::crypto::hash::blake3(gesture_data);
        
        let elapsed = start_time.elapsed().as_millis() as i64;
        
        Some(PoGResult {
            is_valid: is_human && confidence >= self.min_confidence,
            confidence_score: confidence,
            gesture_hash,
            verification_time: elapsed,
            failure_reason: if is_human {
                String::new()
            } else {
                "Gesture does not appear to be human".to_string()
            },
        })
    }
    
    /// Validate basic gesture parameters
    fn validate_gesture(&self, gesture: &GestureInput) -> Option<String> {
        // Check duration (should be 5-10 seconds = 5000-10000 ms)
        let duration = gesture.duration_ms();
        if duration < 3000 || duration > 15000 {
            return Some(format!(
                "Gesture duration {}ms outside acceptable range (3000-15000ms)",
                duration
            ));
        }
        
        // Check sample count (should have enough data points)
        if gesture.sample_count() < 50 {
            return Some("Insufficient sample points".to_string());
        }
        
        // Check that all arrays have same length
        let len = gesture.trajectory_x.len();
        if gesture.trajectory_y.len() != len
            || gesture.accelerometer_x.len() != len
            || gesture.accelerometer_y.len() != len
            || gesture.accelerometer_z.len() != len
            || gesture.gyroscope_x.len() != len
            || gesture.gyroscope_y.len() != len
            || gesture.gyroscope_z.len() != len
        {
            return Some("Sensor array length mismatch".to_string());
        }
        
        None
    }
    
    /// Analyze gesture for humanness characteristics
    /// Returns (is_human, confidence_score)
    fn analyze_humanness(&self, gesture: &GestureInput) -> (bool, f32) {
        let mut score = 0.0f32;
        let mut checks_passed = 0;
        let total_checks = 5;
        
        // Check 1: Natural variation in speed (humans don't move at constant speed)
        if self.check_speed_variation(gesture) {
            score += 0.2;
            checks_passed += 1;
        }
        
        // Check 2: Micro-tremors (human hands have natural tremors)
        if self.check_micro_tremors(gesture) {
            score += 0.2;
            checks_passed += 1;
        }
        
        // Check 3: Acceleration patterns (human movement has smooth acceleration curves)
        if self.check_acceleration_patterns(gesture) {
            score += 0.2;
            checks_passed += 1;
        }
        
        // Check 4: Trajectory smoothness (not too perfect, not too erratic)
        if self.check_trajectory_smoothness(gesture) {
            score += 0.2;
            checks_passed += 1;
        }
        
        // Check 5: Gyroscope correlation (phone movement matches finger movement)
        if self.check_gyro_correlation(gesture) {
            score += 0.2;
            checks_passed += 1;
        }
        
        // Require at least 3 out of 5 checks to pass
        let is_human = checks_passed >= 3;
        
        (is_human, score)
    }
    
    /// Check for natural speed variation
    fn check_speed_variation(&self, gesture: &GestureInput) -> bool {
        if gesture.trajectory_x.len() < 2 {
            return false;
        }
        
        let mut speeds = Vec::new();
        for i in 1..gesture.trajectory_x.len() {
            let dx = gesture.trajectory_x[i] - gesture.trajectory_x[i - 1];
            let dy = gesture.trajectory_y[i] - gesture.trajectory_y[i - 1];
            let speed = (dx * dx + dy * dy).sqrt();
            speeds.push(speed);
        }
        
        // Calculate coefficient of variation
        let avg_speed: f32 = speeds.iter().sum::<f32>() / speeds.len() as f32;
        if avg_speed < 0.001 {
            return false;
        }
        
        let variance: f32 = speeds.iter()
            .map(|s| (s - avg_speed).powi(2))
            .sum::<f32>() / speeds.len() as f32;
        let std_dev = variance.sqrt();
        let cv = std_dev / avg_speed;
        
        // Humans have CV between 0.2 and 2.0 typically
        cv > 0.1 && cv < 3.0
    }
    
    /// Check for micro-tremors characteristic of human hands
    fn check_micro_tremors(&self, gesture: &GestureInput) -> bool {
        // Look for high-frequency small variations in accelerometer data
        if gesture.accelerometer_x.len() < 10 {
            return false;
        }
        
        let mut tremor_detected = false;
        for window in gesture.accelerometer_x.windows(5) {
            let max_diff = window.iter().fold(0.0f32, |acc, &x| acc.max((x - window[0]).abs()));
            if max_diff > 0.01 && max_diff < 0.5 {
                tremor_detected = true;
                break;
            }
        }
        
        tremor_detected
    }
    
    /// Check for natural acceleration patterns
    fn check_acceleration_patterns(&self, gesture: &GestureInput) -> bool {
        // Human movement has smooth acceleration, not jerky
        if gesture.accelerometer_x.len() < 3 {
            return false;
        }
        
        // Check that acceleration doesn't change too abruptly
        let mut abrupt_changes = 0;
        for i in 2..gesture.accelerometer_x.len() {
            let diff = (gesture.accelerometer_x[i] - gesture.accelerometer_x[i - 1]).abs();
            if diff > 2.0 {
                abrupt_changes += 1;
            }
        }
        
        // Allow some abrupt changes but not too many
        abrupt_changes < gesture.accelerometer_x.len() / 10
    }
    
    /// Check trajectory smoothness
    fn check_trajectory_smoothness(&self, gesture: &GestureInput) -> bool {
        // Human gestures are neither perfectly straight nor completely random
        if gesture.trajectory_x.len() < 3 {
            return false;
        }
        
        // Calculate curvature
        let mut total_curvature = 0.0f32;
        for i in 1..gesture.trajectory_x.len() - 1 {
            let dx1 = gesture.trajectory_x[i] - gesture.trajectory_x[i - 1];
            let dy1 = gesture.trajectory_y[i] - gesture.trajectory_y[i - 1];
            let dx2 = gesture.trajectory_x[i + 1] - gesture.trajectory_x[i];
            let dy2 = gesture.trajectory_y[i + 1] - gesture.trajectory_y[i];
            
            // Cross product gives curvature indication
            let cross = dx1 * dy2 - dy1 * dx2;
            total_curvature += cross.abs();
        }
        
        // Should have some curvature but not excessive
        total_curvature > 1.0 && total_curvature < 1000.0
    }
    
    /// Check correlation between finger movement and phone orientation
    fn check_gyro_correlation(&self, gesture: &GestureInput) -> bool {
        // When drawing, people naturally tilt/rotate their phone slightly
        // This checks if gyroscope data correlates with finger movement
        
        if gesture.trajectory_x.len() < 5 || gesture.gyroscope_z.len() < 5 {
            return false;
        }
        
        // Simple correlation check - should have some gyro activity during gesture
        let gyro_activity: f32 = gesture.gyroscope_z.iter()
            .map(|&g| g.abs())
            .sum::<f32>() / gesture.gyroscope_z.len() as f32;
        
        // Some gyro activity expected but not excessive
        gyro_activity > 0.001 && gyro_activity < 5.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn create_test_gesture() -> GestureInput {
        let n = 100;
        let mut trajectory_x = Vec::with_capacity(n);
        let mut trajectory_y = Vec::with_capacity(n);
        let mut accel_x = Vec::with_capacity(n);
        let mut accel_y = Vec::with_capacity(n);
        let mut accel_z = Vec::with_capacity(n);
        let mut gyro_x = Vec::with_capacity(n);
        let mut gyro_y = Vec::with_capacity(n);
        let mut gyro_z = Vec::with_capacity(n);
        
        for i in 0..n {
            let t = i as f32 / n as f32;
            // Simulate a curved gesture
            trajectory_x.push(t * 100.0 + (t * 10.0).sin() * 5.0);
            trajectory_y.push((t * 20.0).sin() * 50.0 + 100.0);
            
            // Add some natural variation
            accel_x.push((t * 10.0).cos() * 0.5);
            accel_y.push((t * 15.0).sin() * 0.3);
            accel_z.push(9.8 + (t * 5.0).sin() * 0.1);
            
            gyro_x.push((t * 5.0).sin() * 0.01);
            gyro_y.push((t * 7.0).cos() * 0.01);
            gyro_z.push((t * 3.0).sin() * 0.02);
        }
        
        GestureInput {
            trajectory_x,
            trajectory_y,
            accelerometer_x: accel_x,
            accelerometer_y: accel_y,
            accelerometer_z: accel_z,
            gyroscope_x: gyro_x,
            gyroscope_y: gyro_y,
            gyroscope_z: gyro_z,
            start_time: 0,
            end_time: 5000, // 5 seconds
        }
    }
    
    #[test]
    fn test_pog_creation() {
        let pog = ProofOfGesture::new(0.85);
        assert_eq!(pog.min_confidence, 0.85);
    }
    
    #[test]
    fn test_gesture_serialization() {
        let gesture = create_test_gesture();
        let bytes = gesture.to_bytes();
        assert!(bytes.is_ok());
        
        let restored = GestureInput::from_bytes(&bytes.unwrap());
        assert!(restored.is_ok());
    }
    
    #[test]
    fn test_gesture_validation() {
        let pog = ProofOfGesture::new(0.85);
        let gesture = create_test_gesture();
        let bytes = gesture.to_bytes().unwrap();
        
        let result = pog.verify(&bytes);
        assert!(result.is_some());
        
        let result = result.unwrap();
        assert!(result.verification_time >= 0);
        assert!(!result.gesture_hash.is_empty());
    }
}
