use nsh_shadcn as ui;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub id: &'static str,
    pub header: &'static str,
    pub kind: &'static str,
    pub status: &'static str,
    pub target: &'static str,
    pub limit: &'static str,
    pub reviewer: &'static str,
}

pub const ASSIGN_REVIEWER: &str = "Assign reviewer";

impl Section {
    pub fn reviewer(&self) -> Option<&'static str> {
        (self.reviewer != ASSIGN_REVIEWER).then_some(self.reviewer)
    }
}

impl ui::DataTableRow for Section {
    fn id(&self) -> &str {
        self.id
    }

    fn value(&self, column: &str) -> ui::DataTableValue<'_> {
        ui::DataTableValue::Text(match column {
            "header" => self.header,
            "type" => self.kind,
            "status" => self.status,
            "target" => self.target,
            "limit" => self.limit,
            "reviewer" => self.reviewer,
            _ => return ui::DataTableValue::None,
        })
    }
}

type Row = [&'static str; 7];

pub fn all() -> Vec<Section> {
    ROWS.iter()
        .map(|&[id, header, kind, status, target, limit, reviewer]| Section {
            id,
            header,
            kind,
            status,
            target,
            limit,
            reviewer,
        })
        .collect()
}

const ROWS: [Row; 68] = [
    ["1", "Cover page", "Cover page", "In Process", "18", "5", "Eddie Lake"],
    ["2", "Table of contents", "Table of contents", "Done", "29", "24", "Eddie Lake"],
    ["3", "Executive summary", "Narrative", "Done", "10", "13", "Eddie Lake"],
    ["4", "Technical approach", "Narrative", "Done", "27", "23", "Jamik Tashpulatov"],
    ["5", "Design", "Narrative", "In Process", "2", "16", "Jamik Tashpulatov"],
    ["6", "Capabilities", "Narrative", "In Process", "20", "8", "Jamik Tashpulatov"],
    ["7", "Integration with existing systems", "Narrative", "In Process", "19", "21", "Jamik Tashpulatov"],
    ["8", "Innovation and Advantages", "Narrative", "Done", "25", "26", "Assign reviewer"],
    ["9", "Overview of EMR's Innovative Solutions", "Technical content", "Done", "7", "23", "Assign reviewer"],
    ["10", "Advanced Algorithms and Machine Learning", "Narrative", "Done", "30", "28", "Assign reviewer"],
    ["11", "Adaptive Communication Protocols", "Narrative", "Done", "9", "31", "Assign reviewer"],
    ["12", "Advantages Over Current Technologies", "Narrative", "Done", "12", "0", "Assign reviewer"],
    ["13", "Past Performance", "Narrative", "Done", "22", "33", "Assign reviewer"],
    ["14", "Customer Feedback and Satisfaction Levels", "Narrative", "Done", "15", "34", "Assign reviewer"],
    ["15", "Implementation Challenges and Solutions", "Narrative", "Done", "3", "35", "Assign reviewer"],
    ["16", "Security Measures and Data Protection Policies", "Narrative", "In Process", "6", "36", "Assign reviewer"],
    ["17", "Scalability and Future Proofing", "Narrative", "Done", "4", "37", "Assign reviewer"],
    ["18", "Cost-Benefit Analysis", "Plain language", "Done", "14", "38", "Assign reviewer"],
    ["19", "User Training and Onboarding Experience", "Narrative", "Done", "17", "39", "Assign reviewer"],
    ["20", "Future Development Roadmap", "Narrative", "Done", "11", "40", "Assign reviewer"],
    ["21", "System Architecture Overview", "Technical content", "In Process", "24", "18", "Maya Johnson"],
    ["22", "Risk Management Plan", "Narrative", "Done", "15", "22", "Carlos Rodriguez"],
    ["23", "Compliance Documentation", "Legal", "In Process", "31", "27", "Sarah Chen"],
    ["24", "API Documentation", "Technical content", "Done", "8", "12", "Raj Patel"],
    ["25", "User Interface Mockups", "Visual", "In Process", "19", "25", "Leila Ahmadi"],
    ["26", "Database Schema", "Technical content", "Done", "22", "20", "Thomas Wilson"],
    ["27", "Testing Methodology", "Technical content", "In Process", "17", "14", "Assign reviewer"],
    ["28", "Deployment Strategy", "Narrative", "Done", "26", "30", "Eddie Lake"],
    ["29", "Budget Breakdown", "Financial", "In Process", "13", "16", "Jamik Tashpulatov"],
    ["30", "Market Analysis", "Research", "Done", "29", "32", "Sophia Martinez"],
    ["31", "Competitor Comparison", "Research", "In Process", "21", "19", "Assign reviewer"],
    ["32", "Maintenance Plan", "Technical content", "Done", "16", "23", "Alex Thompson"],
    ["33", "User Personas", "Research", "In Process", "27", "24", "Nina Patel"],
    ["34", "Accessibility Compliance", "Legal", "Done", "18", "21", "Assign reviewer"],
    ["35", "Performance Metrics", "Technical content", "In Process", "23", "26", "David Kim"],
    ["36", "Disaster Recovery Plan", "Technical content", "Done", "14", "17", "Jamik Tashpulatov"],
    ["37", "Third-party Integrations", "Technical content", "In Process", "25", "28", "Eddie Lake"],
    ["38", "User Feedback Summary", "Research", "Done", "20", "15", "Assign reviewer"],
    ["39", "Localization Strategy", "Narrative", "In Process", "12", "19", "Maria Garcia"],
    ["40", "Mobile Compatibility", "Technical content", "Done", "28", "31", "James Wilson"],
    ["41", "Data Migration Plan", "Technical content", "In Process", "19", "22", "Assign reviewer"],
    ["42", "Quality Assurance Protocols", "Technical content", "Done", "30", "33", "Priya Singh"],
    ["43", "Stakeholder Analysis", "Research", "In Process", "11", "14", "Eddie Lake"],
    ["44", "Environmental Impact Assessment", "Research", "Done", "24", "27", "Assign reviewer"],
    ["45", "Intellectual Property Rights", "Legal", "In Process", "17", "20", "Sarah Johnson"],
    ["46", "Customer Support Framework", "Narrative", "Done", "22", "25", "Jamik Tashpulatov"],
    ["47", "Version Control Strategy", "Technical content", "In Process", "15", "18", "Assign reviewer"],
    ["48", "Continuous Integration Pipeline", "Technical content", "Done", "26", "29", "Michael Chen"],
    ["49", "Regulatory Compliance", "Legal", "In Process", "13", "16", "Assign reviewer"],
    ["50", "User Authentication System", "Technical content", "Done", "28", "31", "Eddie Lake"],
    ["51", "Data Analytics Framework", "Technical content", "In Process", "21", "24", "Jamik Tashpulatov"],
    ["52", "Cloud Infrastructure", "Technical content", "Done", "16", "19", "Assign reviewer"],
    ["53", "Network Security Measures", "Technical content", "In Process", "29", "32", "Lisa Wong"],
    ["54", "Project Timeline", "Planning", "Done", "14", "17", "Eddie Lake"],
    ["55", "Resource Allocation", "Planning", "In Process", "27", "30", "Assign reviewer"],
    ["56", "Team Structure and Roles", "Planning", "Done", "20", "23", "Jamik Tashpulatov"],
    ["57", "Communication Protocols", "Planning", "In Process", "15", "18", "Assign reviewer"],
    ["58", "Success Metrics", "Planning", "Done", "30", "33", "Eddie Lake"],
    ["59", "Internationalization Support", "Technical content", "In Process", "23", "26", "Jamik Tashpulatov"],
    ["60", "Backup and Recovery Procedures", "Technical content", "Done", "18", "21", "Assign reviewer"],
    ["61", "Monitoring and Alerting System", "Technical content", "In Process", "25", "28", "Daniel Park"],
    ["62", "Code Review Guidelines", "Technical content", "Done", "12", "15", "Eddie Lake"],
    ["63", "Documentation Standards", "Technical content", "In Process", "27", "30", "Jamik Tashpulatov"],
    ["64", "Release Management Process", "Planning", "Done", "22", "25", "Assign reviewer"],
    ["65", "Feature Prioritization Matrix", "Planning", "In Process", "19", "22", "Emma Davis"],
    ["66", "Technical Debt Assessment", "Technical content", "Done", "24", "27", "Eddie Lake"],
    ["67", "Capacity Planning", "Planning", "In Process", "21", "24", "Jamik Tashpulatov"],
    ["68", "Service Level Agreements", "Legal", "Done", "26", "29", "Assign reviewer"],
];
