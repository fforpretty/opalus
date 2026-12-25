use serde::{Deserialize, Serialize};

use super::volume::VolumeMatter;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChapterStatus {
    Draft,
    InProgress,
    Completed,
}

impl ChapterStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "in_progress" => Some(Self::InProgress),
            "completed" => Some(Self::Completed),
            _ => None,
        }
    }
}

/// Publishing role for front/back matter chapters. Body chapters use `None`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChapterRole {
    TitlePage,
    Copyright,
    Dedication,
    Toc,
    Preface,
    Afterword,
    Acknowledgments,
    Appendix,
    AuthorBio,
}

impl ChapterRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TitlePage => "title_page",
            Self::Copyright => "copyright",
            Self::Dedication => "dedication",
            Self::Toc => "toc",
            Self::Preface => "preface",
            Self::Afterword => "afterword",
            Self::Acknowledgments => "acknowledgments",
            Self::Appendix => "appendix",
            Self::AuthorBio => "author_bio",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "title_page" => Some(Self::TitlePage),
            "copyright" => Some(Self::Copyright),
            "dedication" => Some(Self::Dedication),
            "toc" => Some(Self::Toc),
            "preface" => Some(Self::Preface),
            "afterword" => Some(Self::Afterword),
            "acknowledgments" => Some(Self::Acknowledgments),
            "appendix" => Some(Self::Appendix),
            "author_bio" => Some(Self::AuthorBio),
            _ => None,
        }
    }

    pub fn default_title(self) -> &'static str {
        match self {
            Self::TitlePage => "Title Page",
            Self::Copyright => "Copyright",
            Self::Dedication => "Dedication",
            Self::Toc => "Contents",
            Self::Preface => "Preface",
            Self::Afterword => "Afterword",
            Self::Acknowledgments => "Acknowledgments",
            Self::Appendix => "Appendix",
            Self::AuthorBio => "About the Author",
        }
    }

    pub fn allowed_matter(self) -> VolumeMatter {
        match self {
            Self::TitlePage
            | Self::Copyright
            | Self::Dedication
            | Self::Toc
            | Self::Preface => VolumeMatter::Front,
            Self::Afterword
            | Self::Acknowledgments
            | Self::Appendix
            | Self::AuthorBio => VolumeMatter::Back,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub project_id: String,
    pub volume_id: Option<String>,
    pub parent_id: Option<String>,
    pub title: String,
    pub content: String,
    pub sort_order: i64,
    pub status: ChapterStatus,
    pub role: Option<ChapterRole>,
    pub word_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Chapter metadata without Markdown body (for tree listing).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChapterSummary {
    pub id: String,
    pub project_id: String,
    pub volume_id: Option<String>,
    pub parent_id: Option<String>,
    pub title: String,
    pub sort_order: i64,
    pub status: ChapterStatus,
    pub role: Option<ChapterRole>,
    /// Derived from the parent volume's matter; `body` when volume_id is null.
    pub matter: VolumeMatter,
    pub word_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl Chapter {
    pub fn into_summary(self, matter: VolumeMatter) -> ChapterSummary {
        ChapterSummary {
            id: self.id,
            project_id: self.project_id,
            volume_id: self.volume_id,
            parent_id: self.parent_id,
            title: self.title,
            sort_order: self.sort_order,
            status: self.status,
            role: self.role,
            matter,
            word_count: self.word_count,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SaveChapterContentInput {
    pub id: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateChapterInput {
    pub project_id: String,
    /// Optional body volume. Omit / null for an independent body chapter.
    #[serde(default)]
    pub volume_id: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub role: Option<ChapterRole>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateChapterInput {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub parent_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMatterChapterInput {
    pub project_id: String,
    pub role: ChapterRole,
    #[serde(default)]
    pub title: Option<String>,
}
