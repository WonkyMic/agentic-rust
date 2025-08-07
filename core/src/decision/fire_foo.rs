use super::super::{FinancialProfile, FOOStep, Money, FIREProgress, FIREImpactAnalysis};
use anyhow::Result;

pub struct FIRECalculator;

impl FIRECalculator {
    pub fn calculate_fire_progress(profile: &FinancialProfile) -> Result<FIREProgress> {
        let net_worth = profile.net_worth()?;
        let fire_percentage = (net_worth.amount / profile.fire_number.amount * 100.0).min(100.0);
        let required_monthly = profile.required_monthly_savings()?;
        
        Ok(FIREProgress {
            current_net_worth: net_worth,
            fire_number: profile.fire_number.clone(),
            fire_percentage,
            years_remaining: profile.years_to_fire(),
            required_monthly_savings: required_monthly,
            current_foo_step: profile.foo_step.clone(),
            next_foo_milestone: Self::get_next_foo_milestone(&profile.foo_step),
        })
    }
    
    pub fn evaluate_decision_impact(
        _decision_description: &str,
        estimated_cost: Option<Money>,
        estimated_income_change: Option<Money>,
        profile: &FinancialProfile,
    ) -> Result<FIREImpactAnalysis> {
        let baseline_progress = Self::calculate_fire_progress(profile)?;
        
        // Create modified profile with decision impact
        let mut modified_profile = profile.clone();
        
        if let Some(cost) = estimated_cost {
            modified_profile.current_assets = modified_profile.current_assets.subtract(&cost)?;
        }
        
        if let Some(income_change) = estimated_income_change {
            // Assume monthly income change impacts annual target
            let annual_change = Money::usd(income_change.amount * 12.0);
            modified_profile.target_annual_income = modified_profile.target_annual_income.add(&annual_change)?;
        }
        
        let projected_progress = Self::calculate_fire_progress(&modified_profile)?;
        
        Ok(FIREImpactAnalysis {
            timeline_change_months: Self::calculate_timeline_impact(&baseline_progress, &projected_progress),
            recommendation: Self::generate_recommendation(&baseline_progress, &projected_progress),
            baseline_progress,
            projected_progress,
        })
    }
    
    fn get_next_foo_milestone(current_step: &FOOStep) -> Option<FOOStep> {
        match current_step {
            FOOStep::Step1DeductionsAndEmployerMatch => Some(FOOStep::Step2HighInterestDebt),
            FOOStep::Step2HighInterestDebt => Some(FOOStep::Step3EmergencyFund),
            FOOStep::Step3EmergencyFund => Some(FOOStep::Step4RothIraMaxOut),
            FOOStep::Step4RothIraMaxOut => Some(FOOStep::Step5HsaMaxOut),
            FOOStep::Step5HsaMaxOut => Some(FOOStep::Step6EmployerRetirementMaxOut),
            FOOStep::Step6EmployerRetirementMaxOut => Some(FOOStep::Step7HyperAccumulation),
            FOOStep::Step7HyperAccumulation => Some(FOOStep::Step8PrepaidFuture),
            FOOStep::Step8PrepaidFuture => Some(FOOStep::Step9LowInterestDebt),
            FOOStep::Step9LowInterestDebt => None, // Final step
        }
    }
    
    fn calculate_timeline_impact(baseline: &FIREProgress, projected: &FIREProgress) -> i32 {
        // Simple calculation - could be enhanced with compound interest
        let baseline_months = baseline.years_remaining as i32 * 12;
        let projected_months = projected.years_remaining as i32 * 12;
        projected_months - baseline_months
    }
    
    fn generate_recommendation(baseline: &FIREProgress, projected: &FIREProgress) -> String {
        let timeline_change = Self::calculate_timeline_impact(baseline, projected);
        
        match timeline_change {
            x if x <= -6 => "Highly recommended - significantly advances FIRE timeline".to_string(),
            x if x <= -1 => "Recommended - advances FIRE timeline".to_string(),
            x if x <= 1 => "Neutral impact on FIRE timeline".to_string(),
            x if x <= 6 => "Proceed with caution - minor delay to FIRE timeline".to_string(),
            _ => "Not recommended - significantly delays FIRE timeline".to_string(),
        }
    }
}
