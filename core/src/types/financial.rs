use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Money {
    pub amount: f64,
    pub currency: String,
}

impl Money {
    pub fn usd(amount: f64) -> Self {
        Self {
            amount,
            currency: "USD".to_string(),
        }
    }
    
    pub fn add(&self, other: &Money) -> anyhow::Result<Money> {
        if self.currency != other.currency {
            anyhow::bail!("Currency mismatch: {} vs {}", self.currency, other.currency);
        }
        Ok(Money {
            amount: self.amount + other.amount,
            currency: self.currency.clone(),
        })
    }
    
    pub fn subtract(&self, other: &Money) -> anyhow::Result<Money> {
        if self.currency != other.currency {
            anyhow::bail!("Currency mismatch: {} vs {}", self.currency, other.currency);
        }
        Ok(Money {
            amount: self.amount - other.amount,
            currency: self.currency.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialProfile {
    pub current_age: u8,
    pub target_retirement_age: u8,
    pub target_annual_income: Money,
    pub current_assets: Money,
    pub current_liabilities: Money,
    pub fire_number: Money,
    pub foo_step: FOOStep,
    pub monthly_budget: MonthlyBudget,
    pub last_updated: DateTime<Utc>,
}

impl Default for FinancialProfile {
    fn default() -> Self {
        let target_annual = Money::usd(150_000.0);
        Self {
            current_age: 33,
            target_retirement_age: 40,
            target_annual_income: target_annual.clone(),
            current_assets: Money::usd(1_000_000.0),
            current_liabilities: Money::usd(150_000.0),
            fire_number: Money::usd(target_annual.amount * 25.0), // 25x rule
            foo_step: FOOStep::Step1DeductionsAndEmployerMatch,
            monthly_budget: MonthlyBudget::default(),
            last_updated: Utc::now(),
        }
    }
}

impl FinancialProfile {
    pub fn net_worth(&self) -> anyhow::Result<Money> {
        self.current_assets.subtract(&self.current_liabilities)
    }
    
    pub fn years_to_fire(&self) -> u8 {
        self.target_retirement_age - self.current_age
    }
    
    pub fn required_monthly_savings(&self) -> anyhow::Result<Money> {
        let net_worth = self.net_worth()?;
        let remaining_needed = self.fire_number.subtract(&net_worth)?;
        let months_remaining = self.years_to_fire() as f64 * 12.0;
        
        Ok(Money::usd(remaining_needed.amount / months_remaining))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FOOStep {
    Step1DeductionsAndEmployerMatch,
    Step2HighInterestDebt,
    Step3EmergencyFund,
    Step4RothIraMaxOut,
    Step5HsaMaxOut,
    Step6EmployerRetirementMaxOut,
    Step7HyperAccumulation,
    Step8PrepaidFuture,
    Step9LowInterestDebt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyBudget {
    pub month_year: String, // "2025-08" format
    pub assets: AssetCategories,
    pub liabilities: LiabilityCategories,
    pub revenue_streams: Vec<RevenueStream>,
    pub operating_expenses: Vec<ExpenseCategory>,
    pub development_budget: Money,
    pub net_cash_flow: Money,
    pub savings_rate: f32, // percentage
}

impl Default for MonthlyBudget {
    fn default() -> Self {
        Self {
            month_year: "2025-08".to_string(),
            assets: AssetCategories::default(),
            liabilities: LiabilityCategories::default(),
            revenue_streams: vec![],
            operating_expenses: vec![],
            development_budget: Money::usd(0.0),
            net_cash_flow: Money::usd(0.0),
            savings_rate: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetCategories {
    pub cash_and_equivalents: Money,
    pub investment_accounts: Money,
    pub retirement_accounts: Money,
    pub real_estate: Money,
    pub business_assets: Money,
    pub personal_property: Money,
    pub other_assets: Money,
}

impl Default for AssetCategories {
    fn default() -> Self {
        Self {
            cash_and_equivalents: Money::usd(0.0),
            investment_accounts: Money::usd(0.0),
            retirement_accounts: Money::usd(0.0),
            real_estate: Money::usd(0.0),
            business_assets: Money::usd(0.0),
            personal_property: Money::usd(0.0),
            other_assets: Money::usd(0.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiabilityCategories {
    pub mortgage: Money,
    pub auto_loans: Money,
    pub student_loans: Money,
    pub credit_cards: Money,
    pub business_debt: Money,
    pub other_liabilities: Money,
}

impl Default for LiabilityCategories {
    fn default() -> Self {
        Self {
            mortgage: Money::usd(0.0),
            auto_loans: Money::usd(0.0),
            student_loans: Money::usd(0.0),
            credit_cards: Money::usd(0.0),
            business_debt: Money::usd(0.0),
            other_liabilities: Money::usd(0.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevenueStream {
    pub id: Uuid,
    pub name: String,
    pub amount: Money,
    pub frequency: PaymentFrequency,
    pub source_type: RevenueType,
    pub start_date: DateTime<Utc>,
    pub end_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RevenueType {
    Salary,
    Consulting,
    Business,
    Investment,
    RealEstate,
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseCategory {
    pub id: Uuid,
    pub name: String,
    pub amount: Money,
    pub frequency: PaymentFrequency,
    pub category: ExpenseType,
    pub is_fixed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExpenseType {
    Housing,
    Transportation,
    Food,
    Utilities,
    Insurance,
    Healthcare,
    Debt,
    Entertainment,
    Development,
    Business,
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PaymentFrequency {
    Weekly,
    BiWeekly,
    Monthly,
    Quarterly,
    Annually,
    OneTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FIREProgress {
    pub current_net_worth: Money,
    pub fire_number: Money,
    pub fire_percentage: f64,
    pub years_remaining: u8,
    pub required_monthly_savings: Money,
    pub current_foo_step: FOOStep,
    pub next_foo_milestone: Option<FOOStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FIREImpactAnalysis {
    pub baseline_progress: FIREProgress,
    pub projected_progress: FIREProgress,
    pub timeline_change_months: i32,
    pub recommendation: String,
}
