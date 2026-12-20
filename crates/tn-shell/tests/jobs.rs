//! Подключение задач к настоящему циклу событий GPUI без дисплея.
#![cfg(target_os = "linux")]

use gpui::{AppContext, AsyncApp, Entity, QuitMode};
use smol::{Timer, channel};
use std::{
    cell::Cell,
    process::Command,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tn_shell::jobs::{Job, JobState};

async fn until<T, E>(
    job: &Entity<Job<T, E>>,
    cx: &AsyncApp,
    condition: impl Fn(&JobState<T, E>) -> bool,
) where
    T: Send + 'static,
    E: Send + 'static,
{
    while !job.read_with(cx, |job, _| condition(job.state())) {
        Timer::after(Duration::from_millis(2)).await;
    }
}

async fn scenarios(cx: &mut AsyncApp) {
    let job = cx.new(|_| Job::<usize, &'static str>::default());
    let (started, worker) = channel::bounded(1);
    let (release, wait) = channel::bounded(1);
    let (finished, finished_rx) = channel::bounded(1);
    job.update(cx, |job, cx| {
        job.start(cx, move |worker| {
            worker.report(255);
            started.send_blocking(worker).unwrap();
            wait.recv_blocking().unwrap();
            finished.send_blocking(()).unwrap();
            Ok(99)
        });
        assert!(!job.retry(cx));
    });
    let worker = worker.recv().await.unwrap();
    until(&job, cx, |s| matches!(s, JobState::Running(Some(100)))).await;
    let attempts = Arc::new(AtomicUsize::new(0));
    job.update(cx, |job, cx| {
        job.start(cx, move |_| match attempts.fetch_add(1, Ordering::SeqCst) {
            0 => Err("offline"),
            _ => Ok(7),
        });
    });
    assert!(worker.is_cancelled());
    until(&job, cx, |s| matches!(s, JobState::Failed("offline"))).await;
    job.update(cx, |job, cx| assert!(job.retry(cx)));
    until(&job, cx, |s| matches!(s, JobState::Succeeded(7))).await;
    release.send(()).await.unwrap();
    finished_rx.recv().await.unwrap();
    worker.report(15);
    Timer::after(Duration::from_millis(10)).await;
    job.update(cx, |job, cx| {
        assert_eq!(job.state(), &JobState::Succeeded(7));
        assert!(!job.retry(cx));
        job.start_async(cx, |_| std::future::pending());
        job.cancel(cx);
        job.cancel(cx);
        assert!(matches!(job.state(), JobState::Cancelled));
        job.reset(cx);
        assert!(matches!(job.state(), JobState::Idle));
        assert!(!job.retry(cx));
    });

    job.update(cx, |job, cx| {
        job.start_async(cx, |_| async { panic!("test worker failure") });
    });
    until(&job, cx, |s| matches!(s, JobState::Panicked)).await;
    let (signal, dropped) = channel::bounded(1);
    job.update(cx, |job, cx| {
        job.start_async(cx, move |worker| {
            signal.try_send(worker).unwrap();
            std::future::pending()
        });
    });
    let worker = dropped.recv().await.unwrap();
    drop(job);
    cx.update(|_| {});
    assert!(worker.is_cancelled());

    let process = cx.new(|_| Job::default());
    process.update(cx, |p, cx| p.start_process(cx, || Command::new("true")));
    until(&process, cx, |s| matches!(s, JobState::Succeeded(_))).await;
    process.update(cx, |p, cx| p.start_process(cx, || Command::new("false")));
    until(&process, cx, |s| matches!(s, JobState::Failed(_))).await;
    process.update(cx, |p, cx| {
        p.start_process(cx, || Command::new("/no/such/program"))
    });
    until(
        &process,
        cx,
        |s| matches!(s, JobState::Failed(e) if e.kind() == std::io::ErrorKind::NotFound),
    )
    .await;
    let temp = tempfile::tempdir().unwrap();
    let child = start_child(&process, temp.path(), cx).await;
    process.update(cx, |p, cx| p.cancel(cx));
    while child.exists() {
        Timer::after(Duration::from_millis(5)).await;
    }
}

async fn start_child(
    process: &Entity<Job<std::process::ExitStatus, std::io::Error>>,
    dir: &std::path::Path,
    cx: &mut AsyncApp,
) -> std::path::PathBuf {
    let pid_path = dir.join("child.pid");
    let file = pid_path.clone();
    process.update(cx, |p, cx| {
        p.start_process(cx, move || {
            let mut command = Command::new("sh");
            command
                .args(["-c", r#"echo $$ > "$1"; exec sleep 12"#, "test"])
                .arg(&file);
            command
        });
    });
    let pid = loop {
        if let Ok(text) = std::fs::read_to_string(&pid_path)
            && let Ok(pid) = text.trim().parse::<u32>()
        {
            break pid;
        }
        Timer::after(Duration::from_millis(5)).await;
    };
    let child = std::path::PathBuf::from(format!("/proc/{pid}"));
    assert!(child.exists());
    child
}

#[test]
fn quitting_cancels_a_job_owned_by_an_application_service() {
    let stopped = Rc::new(Cell::new(false));
    let result = stopped.clone();
    let temp = tempfile::tempdir().unwrap();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            cx.spawn(async move |cx| {
                let process = cx.new(|_| Job::default());
                let child = smol::future::or(
                    async { Some(start_child(&process, temp.path(), cx).await) },
                    async {
                        Timer::after(Duration::from_secs(5)).await;
                        None
                    },
                )
                .await;
                cx.update(|cx| {
                    if let Some(child) = child {
                        // Системный сервис может удерживать сущность после закрытия окна.
                        cx.on_app_quit(move |_| {
                            let process = process.clone();
                            let child = child.clone();
                            let result = result.clone();
                            async move {
                                for _ in 0..50 {
                                    if !child.exists() {
                                        result.set(true);
                                        break;
                                    }
                                    Timer::after(Duration::from_millis(2)).await;
                                }
                                drop(process);
                            }
                        })
                        .detach();
                    }
                    cx.quit();
                });
            })
            .detach();
        });
    assert!(
        stopped.get(),
        "Дочерний процесс пережил завершение программы"
    );
}

#[test]
fn jobs_follow_the_owning_entity() {
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            cx.spawn(async move |cx| {
                let finished = smol::future::or(
                    async {
                        scenarios(cx).await;
                        true
                    },
                    async {
                        Timer::after(Duration::from_secs(8)).await;
                        false
                    },
                )
                .await;
                result.set(finished);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(passed.get(), "Фоновые задачи не завершились вовремя");
}
