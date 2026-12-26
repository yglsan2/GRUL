//! Réglages spécifiques par hyperviseur — CdC §18 (v0.5).

use crate::vm::VirtKind;

#[derive(Debug, Clone)]
pub struct HypervisorTune {
    pub sysctl: Vec<(&'static str, &'static str)>,
    pub modules: Vec<&'static str>,
    pub mask_services: Vec<&'static str>,
    pub enable_services: Vec<&'static str>,
    pub notes: Vec<String>,
}

impl HypervisorTune {
    pub fn is_empty(&self) -> bool {
        self.sysctl.is_empty()
            && self.modules.is_empty()
            && self.mask_services.is_empty()
            && self.enable_services.is_empty()
    }
}

pub fn tune_label(kind: VirtKind) -> &'static str {
    match kind {
        VirtKind::Kvm | VirtKind::Qemu => "KVM/QEMU — VirtIO, guest agent, I/O disque",
        VirtKind::Vmware => "VMware — open-vm-tools, sync horloge",
        VirtKind::Virtualbox => "VirtualBox — guest utils, service headless",
        VirtKind::Hyperv | VirtKind::Microsoft => "Hyper-V — modules intégration, daemons",
        _ => "réglages génériques VM",
    }
}

pub fn tune_for(kind: VirtKind) -> HypervisorTune {
    match kind {
        VirtKind::Kvm | VirtKind::Qemu => HypervisorTune {
            sysctl: vec![
                ("vm.dirty_ratio", "10"),
                ("vm.dirty_background_ratio", "3"),
            ],
            modules: vec![],
            mask_services: vec![],
            enable_services: vec!["qemu-guest-agent.service"],
            notes: vec![
                "Côté hyperviseur : disque VirtIO, réseau VirtIO, discard/trim activé".into(),
                "Proxmox : agent QEMU activé dans les options VM".into(),
            ],
        },
        VirtKind::Vmware => HypervisorTune {
            sysctl: vec![("vm.swappiness", "10")],
            modules: vec![],
            mask_services: vec!["open-vm-tools-sdmp.service"],
            enable_services: vec![
                "open-vm-tools.service",
                "vmtoolsd.service",
            ],
            notes: vec![
                "VMware Tools gère l'horloge et l'arrêt propre de la VM".into(),
            ],
        },
        VirtKind::Virtualbox => HypervisorTune {
            sysctl: vec![],
            modules: vec!["vboxguest", "vboxsf", "vboxvideo"],
            mask_services: vec!["vboxadd-x11.service"],
            enable_services: vec!["vboxadd-service.service"],
            notes: vec![
                "VM sans bureau : Guest Additions en mode headless suffisent".into(),
                "Installez l'ISO Guest Additions si les modules ne se chargent pas".into(),
            ],
        },
        VirtKind::Hyperv | VirtKind::Microsoft => HypervisorTune {
            sysctl: vec![("vm.swappiness", "10")],
            modules: vec!["hv_utils", "hv_netvsc", "hv_storvsc", "hv_vmbus"],
            mask_services: vec![],
            enable_services: vec!["hyperv-daemons.service"],
            notes: vec![
                "Gen2 Azure/Hyper-V : Integration Services via paquets hyperv-*".into(),
            ],
        },
        VirtKind::Amazon | VirtKind::Google => HypervisorTune {
            sysctl: vec![],
            modules: vec![],
            mask_services: vec![],
            enable_services: vec!["cloud-init.service"],
            notes: vec!["Images cloud — metadata et agents gérés par la plateforme".into()],
        },
        _ => HypervisorTune {
            sysctl: vec![],
            modules: vec![],
            mask_services: vec![],
            enable_services: vec![],
            notes: vec![],
        },
    }
}

pub fn sysctl_filename(kind: VirtKind) -> String {
    format!("99-grul-hypervisor-{}.conf", kind_slug(kind))
}

fn kind_slug(kind: VirtKind) -> &'static str {
    match kind {
        VirtKind::Kvm => "kvm",
        VirtKind::Qemu => "qemu",
        VirtKind::Vmware => "vmware",
        VirtKind::Virtualbox => "virtualbox",
        VirtKind::Hyperv => "hyperv",
        VirtKind::Microsoft => "azure",
        VirtKind::Amazon => "aws",
        VirtKind::Google => "gcp",
        VirtKind::Xen => "xen",
        VirtKind::Parallels => "parallels",
        VirtKind::Container => "container",
        VirtKind::Unknown => "unknown",
        VirtKind::None => "none",
    }
}
