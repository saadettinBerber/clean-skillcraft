use super::{Applied, Cleanup, Plan, Result, SkillUpdate};
use std::io::Write;
use std::path::PathBuf;

impl Applied {
    pub(crate) fn report(&self, out: &mut impl Write) -> Result<()> {
        cleanup(out, &self.0.cleanup)?;
        skills(out, &self.0)
    }
}

fn cleanup(out: &mut impl Write, cleanup: &Cleanup) -> Result<()> {
    paths(out, cleanup.links(), "Eski skill bağlantısı kaldırıldı")?;
    paths(out, cleanup.files(), "Eski skill dosyası kaldırıldı")?;
    let message = "Değiştirilmiş veya sahipliği doğrulanamayan dosya korundu";
    paths(out, cleanup.protected(), message)
}

fn paths<'a>(
    out: &mut impl Write,
    mut paths: impl Iterator<Item = &'a PathBuf>,
    message: &str,
) -> Result<()> {
    Ok(paths.try_for_each(|path| writeln!(out, "{message}: {}", path.display()))?)
}

const EMPTY: &str = "Skill kurulumu bulunamadı; önce `clean-skillcraft install` çalıştırın.";

fn skills(out: &mut impl Write, plan: &Plan) -> Result<()> {
    if plan.skills.is_empty() {
        writeln!(out, "{EMPTY}")?;
    }
    plan.skills.iter().try_for_each(|skill| skill.report(out))
}

impl SkillUpdate {
    fn report(&self, out: &mut impl Write) -> Result<()> {
        let status = self.status();
        let path = self.destination.display();
        Ok(writeln!(out, "Skill {}: {status} ({path})", self.name)?)
    }

    fn status(&self) -> String {
        if self.is_linked() {
            return "kaynağa bağlı, güncel".to_owned();
        }
        self.file_status()
    }

    fn file_status(&self) -> String {
        if self.files.is_empty() {
            return "güncel".to_owned();
        }
        self.changed_status()
    }

    fn changed_status(&self) -> String {
        let action = self.action();
        format!("{} dosya {action}", self.files.len())
    }

    fn action(&self) -> &'static str {
        match self.state {
            crate::install::InstallationState::New => "kuruldu",
            _ => "güncellendi",
        }
    }
}
