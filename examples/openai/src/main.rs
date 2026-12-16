//! Runs the full OpenAI route table with a sample response for `GET /models`.

pub mod open_ai_api;

use axum::{extract::State, http::StatusCode};
use open_ai_api::{OpenAIApi, types};

const DEMO_TOKEN: &str = "openai-example";

/// Supplies the sample model list and stubs for the remaining operations.
struct Stub;

impl OpenAIApi for Stub {
    type State = ();

    type AuthContext = ();

    /// List assistants
    ///
    /// Returns a list of assistants.
    async fn list_assistants(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAssistantsQuery,
    ) -> types::ListAssistantsHttpResponse {
        unimplemented!()
    }

    /// Create assistant
    ///
    /// Create an assistant with a model and instructions.
    async fn create_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAssistant,
    ) -> types::CreateAssistantResponse {
        unimplemented!()
    }

    /// Delete assistant
    ///
    /// Delete an assistant.
    async fn delete_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _assistant_id: axum::extract::Path<String>,
    ) -> types::DeleteAssistantHttpResponse {
        unimplemented!()
    }

    /// Retrieve assistant
    ///
    /// Retrieves an assistant.
    async fn get_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _assistant_id: axum::extract::Path<String>,
    ) -> types::GetAssistantResponse {
        unimplemented!()
    }

    /// Modify assistant
    ///
    /// Modifies an assistant.
    async fn modify_assistant(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _assistant_id: axum::extract::Path<String>,
        _body: types::ModifyAssistant,
    ) -> types::ModifyAssistantResponse {
        unimplemented!()
    }

    /// Create speech
    ///
    /// Generates audio from the input text.
    ///
    /// Returns the audio file content, or a stream of audio events.
    ///
    /// The `tts-1`, `tts-1-hd`, `gpt-4o-mini-tts`, `gpt-4o-mini-tts-2025-03-20`, and
    /// `gpt-4o-mini-tts-2025-12-15` models are deprecated and scheduled to shut down
    /// on January 6, 2027. These examples use the existing Speech API; for new
    /// integrations, migrate to `gpt-realtime-2.1-mini` through the
    /// [Realtime API](https://developers.openai.com/api/docs/guides/realtime). See the
    /// [deprecation schedule](https://developers.openai.com/api/docs/deprecations) for migration details.
    async fn create_speech(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateSpeech,
    ) -> types::CreateSpeechResponse {
        unimplemented!()
    }

    /// Create transcription
    ///
    /// Transcribes audio into the input language.
    ///
    /// Returns a transcription object in `json`, `diarized_json`, or `verbose_json`
    /// format, plain text in `text`, `srt`, or `vtt` format, or a stream of
    /// transcript events. Supported formats depend on the model.
    async fn create_transcription(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateTranscription,
    ) -> types::CreateTranscriptionResponse {
        unimplemented!()
    }

    /// Create translation
    ///
    /// Translates audio into English.
    ///
    /// This endpoint supports only `whisper-1`. The endpoint and model are deprecated
    /// and scheduled to shut down on February 26, 2027. Migrate to
    /// `/v1/realtime/translations`, which requires a separate integration. See the
    /// [deprecation schedule](https://developers.openai.com/api/docs/deprecations)
    /// for details.
    async fn create_translation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateTranslation,
    ) -> types::CreateTranslationResponse {
        unimplemented!()
    }

    /// List voice consents
    ///
    /// Returns a list of voice consent recordings.
    async fn list_voice_consents(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVoiceConsentsQuery,
    ) -> types::ListVoiceConsentsResponse {
        unimplemented!()
    }

    /// Create voice consent
    ///
    /// Upload a voice consent recording.
    async fn create_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVoiceConsent,
    ) -> types::CreateVoiceConsentResponse {
        unimplemented!()
    }

    /// Delete voice consent
    ///
    /// Deletes a voice consent recording.
    async fn delete_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _consent_id: axum::extract::Path<String>,
    ) -> types::DeleteVoiceConsentResponse {
        unimplemented!()
    }

    /// Retrieve voice consent
    ///
    /// Retrieves a voice consent recording.
    async fn get_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _consent_id: axum::extract::Path<String>,
    ) -> types::GetVoiceConsentResponse {
        unimplemented!()
    }

    /// Update voice consent
    ///
    /// Updates a voice consent recording (metadata only).
    async fn update_voice_consent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _consent_id: axum::extract::Path<String>,
        _body: types::UpdateVoiceConsent,
    ) -> types::UpdateVoiceConsentResponse {
        unimplemented!()
    }

    /// Create voice
    ///
    /// Creates a voice from a text prompt or from a consent recording and an audio sample.
    ///
    /// For prompt-based creation, send `type: "prompt"` with a `name` and `prompt` as JSON or multipart form data. For creation from an audio sample, send `type: "audio_sample"` with a `name`, `audio_sample`, and `consent` recording ID as multipart form data. The type defaults to `audio_sample` when omitted.
    ///
    /// Returns the saved voice's metadata. Voices created from text prompts are supported only in Live, not in Realtime or the speech endpoint. The response does not include preview audio.
    async fn create_voice_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVoiceMultipart,
    ) -> types::CreateVoiceMultipartResponse {
        unimplemented!()
    }

    /// Create voice
    ///
    /// Creates a voice from a text prompt or from a consent recording and an audio sample.
    ///
    /// For prompt-based creation, send `type: "prompt"` with a `name` and `prompt` as JSON or multipart form data. For creation from an audio sample, send `type: "audio_sample"` with a `name`, `audio_sample`, and `consent` recording ID as multipart form data. The type defaults to `audio_sample` when omitted.
    ///
    /// Returns the saved voice's metadata. Voices created from text prompts are supported only in Live, not in Realtime or the speech endpoint. The response does not include preview audio.
    async fn create_voice_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVoiceJson,
    ) -> types::CreateVoiceJsonResponse {
        unimplemented!()
    }

    /// Delete voice
    ///
    /// Deletes a voice created from a text prompt or an audio sample.
    ///
    /// Requires voice write permission and access to the voice's project. Access to voices created from recordings is limited to eligible customers. See the [custom voices guide](https://developers.openai.com/api/docs/guides/custom-voices).
    ///
    /// Deleting a voice does not delete its consent recording. Deleting an already deleted voice returns a 404 error.
    async fn delete_voice(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _voice_id: axum::extract::Path<String>,
    ) -> types::DeleteVoiceResponse {
        unimplemented!()
    }

    /// List batches
    ///
    /// List your organization's batches.
    async fn list_batches(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListBatchesQuery,
    ) -> types::ListBatchesHttpResponse {
        unimplemented!()
    }

    /// Create batch
    ///
    /// Creates and executes a batch from an uploaded file of requests
    async fn create_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateBatch,
    ) -> types::CreateBatchResponse {
        unimplemented!()
    }

    /// Retrieve batch
    ///
    /// Retrieves a batch.
    async fn retrieve_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _batch_id: axum::extract::Path<String>,
    ) -> types::RetrieveBatchResponse {
        unimplemented!()
    }

    /// Cancel batch
    ///
    /// Cancels an in-progress batch. The batch will be in status `cancelling` for up to 10 minutes, before changing to `cancelled`, where it will have partial results (if any) available in the output file.
    async fn cancel_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _batch_id: axum::extract::Path<String>,
    ) -> types::CancelBatchResponse {
        unimplemented!()
    }

    /// List Chat Completions
    ///
    /// List stored Chat Completions. Only Chat Completions that have been stored
    /// with the `store` parameter set to `true` will be returned.
    async fn list_chat_completions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListChatCompletionsQuery,
    ) -> types::ListChatCompletionsResponse {
        unimplemented!()
    }

    /// Create chat completion
    ///
    /// **Starting a new project?** We recommend trying [Responses](https://developers.openai.com/api/reference/resources/responses)
    /// to take advantage of the latest OpenAI platform features. Compare
    /// [Chat Completions with Responses](https://developers.openai.com/api/docs/guides/migrate-to-responses?api-mode=responses).
    ///
    /// ---
    ///
    /// Creates a model response for the given chat conversation. Learn more in the
    /// [text generation](https://developers.openai.com/api/docs/guides/text), [vision](https://developers.openai.com/api/docs/guides/images-vision),
    /// and [audio](https://developers.openai.com/api/docs/guides/audio) guides.
    ///
    /// Parameter support can differ depending on the model used to generate the
    /// response, particularly for newer reasoning models. Parameters that are only
    /// supported for reasoning models are noted below. For the current state of
    /// unsupported parameters in reasoning models,
    /// [refer to the reasoning guide](https://developers.openai.com/api/docs/guides/reasoning).
    ///
    /// Returns a chat completion object, or a streamed sequence of chat completion
    /// chunk objects if the request is streamed.
    async fn create_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateChatCompletion,
    ) -> types::CreateChatCompletionHttpResponse {
        unimplemented!()
    }

    /// Delete chat completion
    ///
    /// Delete a stored chat completion. Only Chat Completions that have been
    /// created with the `store` parameter set to `true` can be deleted.
    async fn delete_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
    ) -> types::DeleteChatCompletionResponse {
        unimplemented!()
    }

    /// Get chat completion
    ///
    /// Get a stored chat completion. Only Chat Completions that have been created
    /// with the `store` parameter set to `true` will be returned.
    async fn get_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
    ) -> types::GetChatCompletionResponse {
        unimplemented!()
    }

    /// Update chat completion
    ///
    /// Modify a stored chat completion. Only Chat Completions that have been
    /// created with the `store` parameter set to `true` can be modified. Currently,
    /// the only supported modification is to update the `metadata` field.
    async fn update_chat_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
        _body: types::UpdateChatCompletion,
    ) -> types::UpdateChatCompletionResponse {
        unimplemented!()
    }

    /// Get chat messages
    ///
    /// Get the messages in a stored chat completion. Only Chat Completions that
    /// have been created with the `store` parameter set to `true` will be
    /// returned.
    async fn get_chat_completion_messages(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _completion_id: axum::extract::Path<String>,
        _query: types::GetChatCompletionMessagesQuery,
    ) -> types::GetChatCompletionMessagesResponse {
        unimplemented!()
    }

    /// Create completion
    ///
    /// Creates a completion for the provided prompt and parameters.
    ///
    /// Returns a completion object, or a sequence of completion objects if the request is streamed.
    async fn create_completion(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateCompletion,
    ) -> types::CreateCompletionHttpResponse {
        unimplemented!()
    }

    /// List containers
    ///
    /// List Containers
    async fn list_containers(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListContainersQuery,
    ) -> types::ListContainersResponse {
        unimplemented!()
    }

    /// Create container
    ///
    /// Create Container
    async fn create_container(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateContainer,
    ) -> types::CreateContainerResponse {
        unimplemented!()
    }

    /// Delete a container
    ///
    /// Delete Container
    async fn delete_container(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
    ) -> types::DeleteContainerResponse {
        unimplemented!()
    }

    /// Retrieve container
    ///
    /// Retrieve Container
    async fn retrieve_container(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
    ) -> types::RetrieveContainerResponse {
        unimplemented!()
    }

    /// List container files
    ///
    /// List Container files
    async fn list_container_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
        _query: types::ListContainerFilesQuery,
    ) -> types::ListContainerFilesResponse {
        unimplemented!()
    }

    /// Create container file
    ///
    /// Create a Container File
    ///
    /// You can send either a multipart/form-data request with the raw file content, or a JSON request with a file ID.
    async fn create_container_file_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
        _body: types::CreateContainerFileMultipart,
    ) -> types::CreateContainerFileMultipartResponse {
        unimplemented!()
    }

    /// Create container file
    ///
    /// Create a Container File
    ///
    /// You can send either a multipart/form-data request with the raw file content, or a JSON request with a file ID.
    async fn create_container_file_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _container_id: axum::extract::Path<String>,
        _body: types::CreateContainerFileJson,
    ) -> types::CreateContainerFileJsonResponse {
        unimplemented!()
    }

    /// Delete a container file
    ///
    /// Delete Container File
    async fn delete_container_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteContainerFilePath>,
    ) -> types::DeleteContainerFileResponse {
        unimplemented!()
    }

    /// Retrieve container file
    ///
    /// Retrieve Container File
    async fn retrieve_container_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveContainerFilePath>,
    ) -> types::RetrieveContainerFileResponse {
        unimplemented!()
    }

    /// Retrieve container file content
    ///
    /// Retrieve Container File Content
    async fn retrieve_container_file_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveContainerFileContentPath>,
        _accept: types::Accept,
    ) -> types::RetrieveContainerFileContentResponse {
        unimplemented!()
    }

    /// List items
    ///
    /// List all items for a conversation with the given ID.
    async fn list_conversation_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
        _query: types::ListConversationItemsQuery,
    ) -> types::ListConversationItemsResponse {
        unimplemented!()
    }

    /// Create items
    ///
    /// Create items in a conversation with the given ID.
    async fn create_conversation_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
        _query: types::CreateConversationItemsQuery,
        _body: types::CreateConversationItems,
    ) -> types::CreateConversationItemsResponse {
        unimplemented!()
    }

    /// Delete an item
    ///
    /// Delete an item from a conversation with the given IDs.
    async fn delete_conversation_item(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteConversationItemPath>,
    ) -> types::DeleteConversationItemResponse {
        unimplemented!()
    }

    /// Retrieve an item
    ///
    /// Get a single item from a conversation with the given IDs.
    async fn get_conversation_item(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetConversationItemPath>,
        _query: types::GetConversationItemQuery,
    ) -> types::GetConversationItemResponse {
        unimplemented!()
    }

    /// Create embeddings
    ///
    /// Creates an embedding vector representing the input text.
    async fn create_embedding(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateEmbedding,
    ) -> types::CreateEmbeddingHttpResponse {
        unimplemented!()
    }

    /// List evals
    ///
    /// List evaluations for a project.
    async fn list_evals(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListEvalsQuery,
    ) -> types::ListEvalsResponse {
        unimplemented!()
    }

    /// Create eval
    ///
    /// Create the structure of an evaluation that can be used to test a model's performance.
    /// An evaluation is a set of testing criteria and the config for a data source, which dictates the schema of the data used in the evaluation. After creating an evaluation, you can run it on different models and model parameters. We support several types of graders and datasources.
    /// For more information, see the [Evals guide](https://developers.openai.com/api/docs/guides/evals).
    async fn create_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateEval,
    ) -> types::CreateEvalResponse {
        unimplemented!()
    }

    /// Delete an eval
    ///
    /// Delete an evaluation.
    async fn delete_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
    ) -> types::DeleteEvalResponse {
        unimplemented!()
    }

    /// Get an eval
    ///
    /// Get an evaluation by ID.
    async fn get_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
    ) -> types::GetEvalResponse {
        unimplemented!()
    }

    /// Update an eval
    ///
    /// Update certain properties of an evaluation.
    async fn update_eval(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
        _body: types::UpdateEval,
    ) -> types::UpdateEvalResponse {
        unimplemented!()
    }

    /// Get eval runs
    ///
    /// Get a list of runs for an evaluation.
    async fn get_eval_runs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
        _query: types::GetEvalRunsQuery,
    ) -> types::GetEvalRunsResponse {
        unimplemented!()
    }

    /// Create eval run
    ///
    /// Kicks off a new run for a given evaluation, specifying the data source, and what model configuration to use to test. The datasource will be validated against the schema specified in the config of the evaluation.
    async fn create_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _eval_id: axum::extract::Path<String>,
        _body: types::CreateEvalRun,
    ) -> types::CreateEvalRunResponse {
        unimplemented!()
    }

    /// Delete eval run
    ///
    /// Delete an eval run.
    async fn delete_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteEvalRunPath>,
    ) -> types::DeleteEvalRunResponse {
        unimplemented!()
    }

    /// Get an eval run
    ///
    /// Get an evaluation run by ID.
    async fn get_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetEvalRunPath>,
    ) -> types::GetEvalRunResponse {
        unimplemented!()
    }

    /// Cancel eval run
    ///
    /// Cancel an ongoing evaluation run.
    async fn cancel_eval_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CancelEvalRunPath>,
    ) -> types::CancelEvalRunResponse {
        unimplemented!()
    }

    /// Get eval run output items
    ///
    /// Get a list of output items for an evaluation run.
    async fn get_eval_run_output_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetEvalRunOutputItemsPath>,
        _query: types::GetEvalRunOutputItemsQuery,
    ) -> types::GetEvalRunOutputItemsResponse {
        unimplemented!()
    }

    /// Get an output item of an eval run
    ///
    /// Get an evaluation run output item by ID.
    async fn get_eval_run_output_item(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetEvalRunOutputItemPath>,
    ) -> types::GetEvalRunOutputItemResponse {
        unimplemented!()
    }

    /// List files
    ///
    /// Returns a list of files.
    async fn list_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListFilesQuery,
    ) -> types::ListFilesHttpResponse {
        unimplemented!()
    }

    /// Upload file
    ///
    /// Upload a file that can be used across various endpoints. Individual files
    /// can be up to 512 MB, and each project can store up to 2.5 TB of files in
    /// total. There is no organization-wide storage limit. Uploads to this
    /// endpoint are rate-limited to 1,000 requests per minute per authenticated
    /// user.
    ///
    /// - The Assistants API supports files up to 2 million tokens and of specific
    ///   file types. See the [Assistants Tools guide](https://developers.openai.com/api/docs/guides/tools) for
    ///   details.
    /// - The Fine-tuning API only supports `.jsonl` files. The input also has
    ///   certain required formats for fine-tuning
    ///   [chat](https://developers.openai.com/api/docs/guides/supervised-fine-tuning#formatting-your-data) or
    ///   [completions](https://developers.openai.com/api/docs/guides/supervised-fine-tuning#formatting-your-data) models.
    /// - The Batch API only supports `.jsonl` files up to 200 MB in size. The input
    ///   also has a specific required
    ///   [format](https://developers.openai.com/api/docs/guides/batch#1-prepare-your-batch-file).
    /// - For Retrieval or `file_search` ingestion, upload files here first. If
    ///   you need to attach multiple uploaded files to the same vector store, use
    ///   [`/vector_stores/{vector_store_id}/file_batches`](https://developers.openai.com/api/reference/resources/vector_stores/subresources/file_batches/methods/create)
    ///   instead of attaching them one by one. Vector store attachment has separate
    ///   limits from file upload, including 2,000 attached files per minute per
    ///   organization.
    ///
    /// Please [contact us](https://help.openai.com/) if you need to increase these
    /// storage limits.
    async fn create_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateFile,
    ) -> types::CreateFileResponse {
        unimplemented!()
    }

    /// Delete file
    ///
    /// Delete a file and remove it from all vector stores.
    async fn delete_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _file_id: axum::extract::Path<String>,
    ) -> types::DeleteFileHttpResponse {
        unimplemented!()
    }

    /// Retrieve file
    ///
    /// Returns information about a specific file.
    async fn retrieve_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _file_id: axum::extract::Path<String>,
    ) -> types::RetrieveFileResponse {
        unimplemented!()
    }

    /// Retrieve file content
    ///
    /// Returns a response containing the contents of the specified file.
    async fn download_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _file_id: axum::extract::Path<String>,
        _accept: types::Accept,
    ) -> types::DownloadFileResponse {
        unimplemented!()
    }

    /// Run grader
    ///
    /// Run a grader.
    async fn run_grader(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::RunGrader,
    ) -> types::RunGraderHttpResponse {
        unimplemented!()
    }

    /// Validate grader
    ///
    /// Validate a grader.
    async fn validate_grader(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::ValidateGrader,
    ) -> types::ValidateGraderHttpResponse {
        unimplemented!()
    }

    /// List checkpoint permissions
    ///
    /// **NOTE:** This endpoint requires an [admin API key](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/admin_api_keys).
    ///
    /// Organization owners can use this endpoint to view all permissions for a fine-tuned model checkpoint.
    async fn list_fine_tuning_checkpoint_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuned_model_checkpoint: axum::extract::Path<String>,
        _query: types::ListFineTuningCheckpointPermissionsQuery,
    ) -> types::ListFineTuningCheckpointPermissionsResponse {
        unimplemented!()
    }

    /// Create checkpoint permissions
    ///
    /// **NOTE:** Calling this endpoint requires an [admin API key](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/admin_api_keys).
    ///
    /// This enables organization owners to share fine-tuned models with other projects in their organization.
    async fn create_fine_tuning_checkpoint_permission(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuned_model_checkpoint: axum::extract::Path<String>,
        _body: types::CreateFineTuningCheckpointPermission,
    ) -> types::CreateFineTuningCheckpointPermissionResponse {
        unimplemented!()
    }

    /// Delete checkpoint permission
    ///
    /// **NOTE:** This endpoint requires an [admin API key](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/admin_api_keys).
    ///
    /// Organization owners can use this endpoint to delete a permission for a fine-tuned model checkpoint.
    async fn delete_fine_tuning_checkpoint_permission(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteFineTuningCheckpointPermissionPath>,
    ) -> types::DeleteFineTuningCheckpointPermissionHttpResponse {
        unimplemented!()
    }

    /// List fine-tuning jobs
    ///
    /// List your organization's fine-tuning jobs
    async fn list_paginated_fine_tuning_jobs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListPaginatedFineTuningJobsQuery,
    ) -> types::ListPaginatedFineTuningJobsHttpResponse {
        unimplemented!()
    }

    /// Create fine-tuning job
    ///
    /// Creates a fine-tuning job which begins the process of creating a new model from a given dataset.
    ///
    /// Response includes details of the enqueued job including job status and the name of the fine-tuned models once complete.
    ///
    /// [Learn more about fine-tuning](https://developers.openai.com/api/docs/guides/model-optimization)
    async fn create_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateFineTuningJob,
    ) -> types::CreateFineTuningJobResponse {
        unimplemented!()
    }

    /// Retrieve fine-tuning job
    ///
    /// Get info about a fine-tuning job.
    ///
    /// [Learn more about fine-tuning](https://developers.openai.com/api/docs/guides/model-optimization)
    async fn retrieve_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::RetrieveFineTuningJobResponse {
        unimplemented!()
    }

    /// Cancel fine-tuning
    ///
    /// Immediately cancel a fine-tune job.
    async fn cancel_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::CancelFineTuningJobResponse {
        unimplemented!()
    }

    /// List fine-tuning checkpoints
    ///
    /// List checkpoints for a fine-tuning job.
    async fn list_fine_tuning_job_checkpoints(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
        _query: types::ListFineTuningJobCheckpointsQuery,
    ) -> types::ListFineTuningJobCheckpointsHttpResponse {
        unimplemented!()
    }

    /// List fine-tuning events
    ///
    /// Get status updates for a fine-tuning job.
    async fn list_fine_tuning_events(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
        _query: types::ListFineTuningEventsQuery,
    ) -> types::ListFineTuningEventsResponse {
        unimplemented!()
    }

    /// Pause fine-tuning
    ///
    /// Pause a fine-tune job.
    async fn pause_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::PauseFineTuningJobResponse {
        unimplemented!()
    }

    /// Resume fine-tuning
    ///
    /// Resume a fine-tune job.
    async fn resume_fine_tuning_job(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _fine_tuning_job_id: axum::extract::Path<String>,
    ) -> types::ResumeFineTuningJobResponse {
        unimplemented!()
    }

    /// Create image edit
    ///
    /// Creates an edited or extended image given one or more source images and a prompt. This endpoint supports GPT Image models.
    async fn create_image_edit_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateImageEditMultipart,
    ) -> types::CreateImageEditMultipartResponse {
        unimplemented!()
    }

    /// Create image edit
    ///
    /// Creates an edited or extended image given one or more source images and a prompt. This endpoint supports GPT Image models.
    async fn create_image_edit_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateImageEditJson,
    ) -> types::CreateImageEditJsonResponse {
        unimplemented!()
    }

    /// Create image
    ///
    /// Creates an image given a prompt using a GPT Image model. [Learn more](https://developers.openai.com/api/docs/guides/images-vision).
    async fn create_image(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateImage,
    ) -> types::CreateImageResponse {
        unimplemented!()
    }

    /// Create image variation
    ///
    /// This endpoint is retired and no longer available. Use the image edits endpoint with a GPT Image model and a prompt to create a variation of an image. The request and response schemas below describe the legacy contract.
    async fn create_image_variation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateImageVariation,
    ) -> types::CreateImageVariationResponse {
        unimplemented!()
    }

    /// Create session
    ///
    /// Create a Live WebRTC session or place an outbound SIP call. Start with the
    /// [Live prompting guide](https://developers.openai.com/api/docs/guides/live-prompting) for session configuration
    /// and [Telephony and SIP](https://developers.openai.com/api/docs/guides/voice-sip?api=live#place-an-outbound-call)
    /// for trunk setup and call monitoring.
    ///
    /// Set transport.type to `webrtc` and supply an SDP offer, or set it to `sip`
    /// and supply an E.164 destination and trunk credentials.
    /// Ringing is limited to 3 minutes and connected calls to 2 hours; these limits
    /// are not configurable in the request.
    ///
    /// Returns `201 Created` after session initialization. WebRTC responses include an
    /// SDP answer. SIP responses do not wait for the callee to answer. Attach a
    /// sideband connection using session.id to monitor SIP call progress.
    ///
    /// Each SIP request creates a new call. If a request times out or the connection
    /// fails, retry with caution: the original request may have succeeded, and a
    /// retry can place another call.
    async fn create_live(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateLive,
    ) -> types::CreateLiveResponse {
        unimplemented!()
    }

    /// Accept call
    ///
    /// Accept an incoming SIP call. Supply session with type live, the model, and startup configuration. Before accepting calls, follow the [Live prompting guide](https://developers.openai.com/api/docs/guides/live-prompting) to write frontend conversation instructions and a separate backend prompt. SIP media format is negotiated; omit audio.format.
    async fn accept_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::AcceptLiveSession,
    ) -> types::AcceptLiveSessionResponse {
        unimplemented!()
    }

    /// Fork session
    ///
    /// Fork a stored Live session onto a new WebRTC connection.
    async fn fork_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::ForkLiveSession,
    ) -> types::ForkLiveSessionResponse {
        unimplemented!()
    }

    /// Hang up session
    ///
    /// End a SIP call identified by session_id.
    async fn hangup_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
    ) -> types::HangupLiveSessionResponse {
        unimplemented!()
    }

    /// Transfer call
    ///
    /// Transfer a SIP call to another destination. Supply a nonblank target_uri for the SIP Refer-To header.
    async fn refer_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::ReferLiveSession,
    ) -> types::ReferLiveSessionResponse {
        unimplemented!()
    }

    /// Reject call
    ///
    /// Reject an incoming SIP call. Send a required SIP rejection status_code between 300 and 699.
    async fn reject_live_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::RejectLiveSession,
    ) -> types::RejectLiveSessionResponse {
        unimplemented!()
    }

    /// Return an empty model list for local clients exercising the generated router.
    async fn list_models(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::ListModelsHttpResponse {
        types::ListModelsHttpResponse::Status200Json {
            body: types::ListModelsResponse {
                object: types::ListModelsResponseObject::List,
                data: Vec::new(),
            },
        }
    }

    /// Delete a fine-tuned model
    ///
    /// Delete a fine-tuned model. You must have the Owner role in your organization to delete a model.
    async fn delete_model(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _model: axum::extract::Path<String>,
    ) -> types::DeleteModelHttpResponse {
        unimplemented!()
    }

    /// Retrieve model
    ///
    /// Retrieves a model instance, providing basic information about the model such as the owner and permissioning.
    async fn retrieve_model(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _model: axum::extract::Path<String>,
    ) -> types::RetrieveModelResponse {
        unimplemented!()
    }

    /// Create moderation
    ///
    /// Classifies if text and/or image inputs are potentially harmful. Learn
    /// more in the [moderation guide](https://developers.openai.com/api/docs/guides/moderation).
    async fn create_moderation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateModeration,
    ) -> types::CreateModerationHttpResponse {
        unimplemented!()
    }

    /// List all organization and project API keys.
    ///
    /// List organization API keys
    async fn admin_api_keys_list(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::AdminApiKeysListQuery,
    ) -> types::AdminApiKeysListResponse {
        unimplemented!()
    }

    /// Create admin API key
    ///
    /// Create an organization admin API key
    async fn admin_api_keys_create(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::AdminApiKeysCreate,
    ) -> types::AdminApiKeysCreateResponse {
        unimplemented!()
    }

    /// Delete admin API key
    ///
    /// Delete an organization admin API key
    async fn admin_api_keys_delete(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _key_id: axum::extract::Path<String>,
    ) -> types::AdminApiKeysDeleteResponse {
        unimplemented!()
    }

    /// Retrieve admin API key
    ///
    /// Retrieve a single organization API key
    async fn admin_api_keys_get(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _key_id: axum::extract::Path<String>,
    ) -> types::AdminApiKeysGetResponse {
        unimplemented!()
    }

    /// List audit logs
    ///
    /// List user actions and configuration changes within this organization.
    async fn list_audit_logs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAuditLogsQuery,
    ) -> types::ListAuditLogsHttpResponse {
        unimplemented!()
    }

    /// List organization certificates
    ///
    /// List uploaded certificates for this organization.
    async fn list_organization_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListOrganizationCertificatesQuery,
    ) -> types::ListOrganizationCertificatesResponse {
        unimplemented!()
    }

    /// Upload certificate
    ///
    /// Upload a certificate to the organization. This does **not** automatically activate the certificate.
    ///
    /// Organizations can upload up to 50 certificates.
    async fn upload_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::UploadCertificate,
    ) -> types::UploadCertificateResponse {
        unimplemented!()
    }

    /// Activate certificates for organization
    ///
    /// Activate certificates at the organization level.
    ///
    /// You can atomically and idempotently activate up to 10 certificates at a time.
    async fn activate_organization_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::ActivateOrganizationCertificates,
    ) -> types::ActivateOrganizationCertificatesResponse {
        unimplemented!()
    }

    /// Deactivate certificates for organization
    ///
    /// Deactivate certificates at the organization level.
    ///
    /// You can atomically and idempotently deactivate up to 10 certificates at a time.
    async fn deactivate_organization_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::DeactivateOrganizationCertificates,
    ) -> types::DeactivateOrganizationCertificatesResponse {
        unimplemented!()
    }

    /// Delete certificate
    ///
    /// Delete a certificate from the organization.
    ///
    /// The certificate must be inactive for the organization and all projects.
    async fn delete_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _certificate_id: axum::extract::Path<String>,
    ) -> types::DeleteCertificateHttpResponse {
        unimplemented!()
    }

    /// Get certificate
    ///
    /// Get a certificate that has been uploaded to the organization.
    ///
    /// You can get a certificate regardless of whether it is active or not.
    async fn get_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _certificate_id: axum::extract::Path<String>,
        _query: types::GetCertificateQuery,
    ) -> types::GetCertificateResponse {
        unimplemented!()
    }

    /// Modify certificate
    ///
    /// Modify a certificate. Note that only the name can be modified.
    async fn modify_certificate(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _certificate_id: axum::extract::Path<String>,
        _body: types::ModifyCertificate,
    ) -> types::ModifyCertificateResponse {
        unimplemented!()
    }

    /// Costs
    ///
    /// Get costs details for the organization.
    async fn usage_costs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageCostsQuery,
    ) -> types::UsageCostsResponse {
        unimplemented!()
    }

    /// Retrieve organization data retention
    ///
    /// Retrieves organization data retention controls.
    async fn retrieve_organization_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::RetrieveOrganizationDataRetentionResponse {
        unimplemented!()
    }

    /// Update organization data retention
    ///
    /// Updates organization data retention controls.
    async fn update_organization_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::UpdateOrganizationDataRetention,
    ) -> types::UpdateOrganizationDataRetentionResponse {
        unimplemented!()
    }

    /// List groups
    ///
    /// Lists all groups in the organization.
    async fn list_groups(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListGroupsQuery,
    ) -> types::ListGroupsResponse {
        unimplemented!()
    }

    /// Create group
    ///
    /// Creates a new group in the organization.
    async fn create_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateGroup,
    ) -> types::CreateGroupResponse {
        unimplemented!()
    }

    /// Delete group
    ///
    /// Deletes a group from the organization.
    async fn delete_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
    ) -> types::DeleteGroupResponse {
        unimplemented!()
    }

    /// Retrieve group
    ///
    /// Retrieves a group.
    async fn retrieve_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
    ) -> types::RetrieveGroupResponse {
        unimplemented!()
    }

    /// Update group
    ///
    /// Updates a group's information.
    async fn update_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _body: types::UpdateGroup,
    ) -> types::UpdateGroupResponse {
        unimplemented!()
    }

    /// List group organization role assignments
    ///
    /// Lists the organization roles assigned to a group within the organization.
    async fn list_group_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _query: types::ListGroupRoleAssignmentsQuery,
    ) -> types::ListGroupRoleAssignmentsResponse {
        unimplemented!()
    }

    /// Assign organization role to group
    ///
    /// Assigns an organization role to a group within the organization.
    async fn assign_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _body: types::AssignGroupRole,
    ) -> types::AssignGroupRoleResponse {
        unimplemented!()
    }

    /// Unassign organization role from group
    ///
    /// Unassigns an organization role from a group within the organization.
    async fn unassign_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignGroupRolePath>,
    ) -> types::UnassignGroupRoleResponse {
        unimplemented!()
    }

    /// Retrieve group organization role
    ///
    /// Retrieves an organization role assigned to a group.
    async fn retrieve_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveGroupRolePath>,
    ) -> types::RetrieveGroupRoleResponse {
        unimplemented!()
    }

    /// List group users
    ///
    /// Lists the users assigned to a group.
    async fn list_group_users(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _query: types::ListGroupUsersQuery,
    ) -> types::ListGroupUsersResponse {
        unimplemented!()
    }

    /// Add group user
    ///
    /// Adds a user to a group.
    async fn add_group_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _group_id: axum::extract::Path<String>,
        _body: types::AddGroupUser,
    ) -> types::AddGroupUserResponse {
        unimplemented!()
    }

    /// Remove group user
    ///
    /// Removes a user from a group.
    async fn remove_group_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RemoveGroupUserPath>,
    ) -> types::RemoveGroupUserResponse {
        unimplemented!()
    }

    /// Retrieve group user
    ///
    /// Retrieves a user in a group.
    async fn retrieve_group_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveGroupUserPath>,
    ) -> types::RetrieveGroupUserResponse {
        unimplemented!()
    }

    /// List invites
    ///
    /// Returns a list of invites in the organization.
    async fn list_invites(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListInvitesQuery,
    ) -> types::ListInvitesResponse {
        unimplemented!()
    }

    /// Create invite
    ///
    /// Create an invite for a user to the organization. The invite must be accepted by the user before they have access to the organization.
    async fn invite_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::InviteUser,
    ) -> types::InviteUserResponse {
        unimplemented!()
    }

    /// Delete invite
    ///
    /// Delete an invite. If the invite has already been accepted, it cannot be deleted.
    async fn delete_invite(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _invite_id: axum::extract::Path<String>,
    ) -> types::DeleteInviteResponse {
        unimplemented!()
    }

    /// Retrieve invite
    ///
    /// Retrieves an invite.
    async fn retrieve_invite(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _invite_id: axum::extract::Path<String>,
    ) -> types::RetrieveInviteResponse {
        unimplemented!()
    }

    /// List projects
    ///
    /// Returns a list of projects.
    async fn list_projects(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListProjectsQuery,
    ) -> types::ListProjectsResponse {
        unimplemented!()
    }

    /// Create project
    ///
    /// Create a new project in the organization. Projects can be created and archived, but cannot be deleted.
    async fn create_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateProject,
    ) -> types::CreateProjectResponse {
        unimplemented!()
    }

    /// Retrieve project
    ///
    /// Retrieves a project.
    async fn retrieve_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectResponse {
        unimplemented!()
    }

    /// Modify project
    ///
    /// Modifies a project in the organization.
    async fn modify_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::ModifyProject,
    ) -> types::ModifyProjectResponse {
        unimplemented!()
    }

    /// List project API keys
    ///
    /// Returns a list of API keys in the project.
    async fn list_project_api_keys(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectApiKeysQuery,
    ) -> types::ListProjectApiKeysResponse {
        unimplemented!()
    }

    /// Delete project API key
    ///
    /// Deletes an API key from the project, including keys owned by service accounts.
    ///
    /// Requires permission to write project API keys. Deleting a service-account key
    /// does not delete the service account or its other keys.
    ///
    /// Returns confirmation of the key deletion.
    async fn delete_project_api_key(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectApiKeyPath>,
    ) -> types::DeleteProjectApiKeyResponse {
        unimplemented!()
    }

    /// Retrieve project API key
    ///
    /// Retrieves an API key in the project.
    async fn retrieve_project_api_key(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectApiKeyPath>,
    ) -> types::RetrieveProjectApiKeyResponse {
        unimplemented!()
    }

    /// Update project API key
    ///
    /// Updates the scopes and/or expiration of an existing API key in the project, including a
    /// service-account-owned key. Requires permission to write project API keys.
    ///
    /// Provide at least one of `scopes` or `expires_in_seconds`. Omitted fields stay
    /// unchanged; neither field accepts `null`. Both changes are saved together.
    ///
    /// `scopes` replaces the key's scope restrictions using the same scope identifiers
    /// as the dashboard. An empty array means All permissions, subject to the owner's
    /// effective access; it does not mean no access. Use `["api.all.read"]` for read-only
    /// access or specific scopes such as `["api.files.read"]` for restricted access.
    /// This does not change user or service-account roles or grant admin permissions.
    /// Scope changes follow the same authentication-cache propagation as dashboard edits.
    ///
    /// Provide `expires_in_seconds` to set the expiration relative to this request.
    /// The value must satisfy the organization's and project's expiry policies.
    /// Expired keys cannot be updated. Retrying resets the expiration relative to
    /// the new request. The response contains only the redacted key, not its secret.
    async fn update_project_api_key(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectApiKeyPath>,
        _body: types::UpdateProjectApiKey,
    ) -> types::UpdateProjectApiKeyResponse {
        unimplemented!()
    }

    /// Archive project
    ///
    /// Archives a project in the organization. Archived projects cannot be used or updated.
    async fn archive_project(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::ArchiveProjectResponse {
        unimplemented!()
    }

    /// List project certificates
    ///
    /// List certificates for this project.
    async fn list_project_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectCertificatesQuery,
    ) -> types::ListProjectCertificatesHttpResponse {
        unimplemented!()
    }

    /// Activate certificates for project
    ///
    /// Activate certificates at the project level.
    ///
    /// You can atomically and idempotently activate up to 10 certificates at a time.
    async fn activate_project_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::ActivateProjectCertificates,
    ) -> types::ActivateProjectCertificatesResponse {
        unimplemented!()
    }

    /// Deactivate certificates for project
    ///
    /// Deactivate certificates at the project level. You can atomically and
    /// idempotently deactivate up to 10 certificates at a time.
    async fn deactivate_project_certificates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::DeactivateProjectCertificates,
    ) -> types::DeactivateProjectCertificatesResponse {
        unimplemented!()
    }

    /// Retrieve project data retention
    ///
    /// Retrieves project data retention controls.
    async fn retrieve_project_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectDataRetentionResponse {
        unimplemented!()
    }

    /// Update project data retention
    ///
    /// Updates project data retention controls.
    async fn update_project_data_retention(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::UpdateProjectDataRetention,
    ) -> types::UpdateProjectDataRetentionResponse {
        unimplemented!()
    }

    /// List project groups
    ///
    /// Lists the groups that have access to a project.
    async fn list_project_groups(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectGroupsQuery,
    ) -> types::ListProjectGroupsResponse {
        unimplemented!()
    }

    /// Add project group
    ///
    /// Grants a group access to a project.
    async fn add_project_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::AddProjectGroup,
    ) -> types::AddProjectGroupResponse {
        unimplemented!()
    }

    /// Remove project group
    ///
    /// Revokes a group's access to a project.
    async fn remove_project_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RemoveProjectGroupPath>,
    ) -> types::RemoveProjectGroupResponse {
        unimplemented!()
    }

    /// Retrieve project group
    ///
    /// Retrieves a project's group.
    async fn retrieve_project_group(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectGroupPath>,
        _query: types::RetrieveProjectGroupQuery,
    ) -> types::RetrieveProjectGroupResponse {
        unimplemented!()
    }

    /// Retrieve project hosted tool permissions
    ///
    /// Returns hosted tool permissions for a project.
    async fn retrieve_project_hosted_tool_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectHostedToolPermissionsResponse {
        unimplemented!()
    }

    /// Modify project hosted tool permissions
    ///
    /// Updates hosted tool permissions for a project.
    async fn update_project_hosted_tool_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::UpdateProjectHostedToolPermissions,
    ) -> types::UpdateProjectHostedToolPermissionsResponse {
        unimplemented!()
    }

    /// Delete project model permissions
    ///
    /// Deletes model permissions for a project.
    async fn delete_project_model_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::DeleteProjectModelPermissionsResponse {
        unimplemented!()
    }

    /// Retrieve project model permissions
    ///
    /// Returns model permissions for a project.
    async fn retrieve_project_model_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::RetrieveProjectModelPermissionsResponse {
        unimplemented!()
    }

    /// Modify project model permissions
    ///
    /// Updates model permissions for a project.
    async fn update_project_model_permissions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::UpdateProjectModelPermissions,
    ) -> types::UpdateProjectModelPermissionsResponse {
        unimplemented!()
    }

    /// List project rate limits
    ///
    /// Returns the rate limits per model for a project.
    async fn list_project_rate_limits(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectRateLimitsQuery,
    ) -> types::ListProjectRateLimitsResponse {
        unimplemented!()
    }

    /// Modify project rate limit
    ///
    /// Updates a project rate limit.
    async fn update_project_rate_limits(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectRateLimitsPath>,
        _body: types::UpdateProjectRateLimits,
    ) -> types::UpdateProjectRateLimitsResponse {
        unimplemented!()
    }

    /// List project service accounts
    ///
    /// Returns a list of service accounts in the project.
    async fn list_project_service_accounts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectServiceAccountsQuery,
    ) -> types::ListProjectServiceAccountsResponse {
        unimplemented!()
    }

    /// Create project service account
    ///
    /// Creates a new service account in the project. By default, this also returns an unredacted API key for the service account.
    async fn create_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectServiceAccount,
    ) -> types::CreateProjectServiceAccountResponse {
        unimplemented!()
    }

    /// Delete project service account
    ///
    /// Deletes a service account from the project.
    ///
    /// Returns confirmation of service account deletion, or an error if the project
    /// is archived (archived projects have no service accounts).
    async fn delete_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectServiceAccountPath>,
    ) -> types::DeleteProjectServiceAccountResponse {
        unimplemented!()
    }

    /// Retrieve project service account
    ///
    /// Retrieves a service account in the project.
    async fn retrieve_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectServiceAccountPath>,
    ) -> types::RetrieveProjectServiceAccountResponse {
        unimplemented!()
    }

    /// Update project service account
    ///
    /// Updates a service account in the project.
    async fn update_project_service_account(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectServiceAccountPath>,
        _body: types::UpdateProjectServiceAccount,
    ) -> types::UpdateProjectServiceAccountResponse {
        unimplemented!()
    }

    /// List project spend alerts
    ///
    /// Lists project spend alerts.
    async fn list_project_spend_alerts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectSpendAlertsQuery,
    ) -> types::ListProjectSpendAlertsResponse {
        unimplemented!()
    }

    /// Create project spend alert
    ///
    /// Creates a project spend alert.
    async fn create_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectSpendAlert,
    ) -> types::CreateProjectSpendAlertResponse {
        unimplemented!()
    }

    /// Delete project spend alert
    ///
    /// Deletes a project spend alert.
    async fn delete_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectSpendAlertPath>,
    ) -> types::DeleteProjectSpendAlertResponse {
        unimplemented!()
    }

    /// Retrieve project spend alert
    ///
    /// Retrieves a project spend alert.
    async fn retrieve_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectSpendAlertPath>,
    ) -> types::RetrieveProjectSpendAlertResponse {
        unimplemented!()
    }

    /// Update project spend alert
    ///
    /// Updates a project spend alert.
    async fn update_project_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectSpendAlertPath>,
        _body: types::UpdateProjectSpendAlert,
    ) -> types::UpdateProjectSpendAlertResponse {
        unimplemented!()
    }

    /// List project users
    ///
    /// Returns a list of users in the project.
    async fn list_project_users(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectUsersQuery,
    ) -> types::ListProjectUsersResponse {
        unimplemented!()
    }

    /// Create project user
    ///
    /// Adds a user to the project. Users must already be members of the organization to be added to a project.
    async fn create_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectUser,
    ) -> types::CreateProjectUserResponse {
        unimplemented!()
    }

    /// Delete project user
    ///
    /// Deletes a user from the project.
    ///
    /// Returns confirmation of project user deletion, or an error if the project is
    /// archived (archived projects have no users).
    async fn delete_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectUserPath>,
    ) -> types::DeleteProjectUserResponse {
        unimplemented!()
    }

    /// Retrieve project user
    ///
    /// Retrieves a user in the project.
    async fn retrieve_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectUserPath>,
    ) -> types::RetrieveProjectUserResponse {
        unimplemented!()
    }

    /// Modify project user
    ///
    /// Modifies a user's role in the project.
    async fn modify_project_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ModifyProjectUserPath>,
        _body: types::ModifyProjectUser,
    ) -> types::ModifyProjectUserResponse {
        unimplemented!()
    }

    /// List organization roles
    ///
    /// Lists the roles configured for the organization.
    async fn list_roles(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListRolesQuery,
    ) -> types::ListRolesResponse {
        unimplemented!()
    }

    /// Create organization role
    ///
    /// Creates a custom role for the organization.
    async fn create_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRole,
    ) -> types::CreateRoleResponse {
        unimplemented!()
    }

    /// Delete organization role
    ///
    /// Deletes a custom role from the organization.
    async fn delete_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _role_id: axum::extract::Path<String>,
    ) -> types::DeleteRoleResponse {
        unimplemented!()
    }

    /// Retrieve organization role
    ///
    /// Retrieves an organization role.
    async fn retrieve_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _role_id: axum::extract::Path<String>,
    ) -> types::RetrieveRoleResponse {
        unimplemented!()
    }

    /// Update organization role
    ///
    /// Updates an existing organization role.
    async fn update_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _role_id: axum::extract::Path<String>,
        _body: types::UpdateRole,
    ) -> types::UpdateRoleResponse {
        unimplemented!()
    }

    /// List organization spend alerts
    ///
    /// Lists organization spend alerts.
    async fn list_organization_spend_alerts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListOrganizationSpendAlertsQuery,
    ) -> types::ListOrganizationSpendAlertsResponse {
        unimplemented!()
    }

    /// Create organization spend alert
    ///
    /// Creates an organization spend alert.
    async fn create_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateOrganizationSpendAlert,
    ) -> types::CreateOrganizationSpendAlertResponse {
        unimplemented!()
    }

    /// Delete organization spend alert
    ///
    /// Deletes an organization spend alert.
    async fn delete_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _alert_id: axum::extract::Path<String>,
    ) -> types::DeleteOrganizationSpendAlertResponse {
        unimplemented!()
    }

    /// Retrieve organization spend alert
    ///
    /// Retrieves an organization spend alert.
    async fn retrieve_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _alert_id: axum::extract::Path<String>,
    ) -> types::RetrieveOrganizationSpendAlertResponse {
        unimplemented!()
    }

    /// Update organization spend alert
    ///
    /// Updates an organization spend alert.
    async fn update_organization_spend_alert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _alert_id: axum::extract::Path<String>,
        _body: types::UpdateOrganizationSpendAlert,
    ) -> types::UpdateOrganizationSpendAlertResponse {
        unimplemented!()
    }

    /// Audio speeches
    ///
    /// Get audio speeches usage details for the organization.
    async fn usage_audio_speeches(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageAudioSpeechesQuery,
    ) -> types::UsageAudioSpeechesResponse {
        unimplemented!()
    }

    /// Audio transcriptions
    ///
    /// Get audio transcriptions usage details for the organization.
    async fn usage_audio_transcriptions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageAudioTranscriptionsQuery,
    ) -> types::UsageAudioTranscriptionsResponse {
        unimplemented!()
    }

    /// Code interpreter sessions
    ///
    /// Get code interpreter sessions usage details for the organization.
    async fn usage_code_interpreter_sessions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageCodeInterpreterSessionsQuery,
    ) -> types::UsageCodeInterpreterSessionsResponse {
        unimplemented!()
    }

    /// Completions
    ///
    /// Get completions usage details for the organization.
    async fn usage_completions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageCompletionsQuery,
    ) -> types::UsageCompletionsResponse {
        unimplemented!()
    }

    /// Embeddings
    ///
    /// Get embeddings usage details for the organization.
    async fn usage_embeddings(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageEmbeddingsQuery,
    ) -> types::UsageEmbeddingsResponse {
        unimplemented!()
    }

    /// File search calls
    ///
    /// Get file search calls usage details for the organization.
    async fn usage_file_search_calls(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageFileSearchCallsQuery,
    ) -> types::UsageFileSearchCallsResponse {
        unimplemented!()
    }

    /// Images
    ///
    /// Get images usage details for the organization.
    async fn usage_images(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageImagesQuery,
    ) -> types::UsageImagesResponse {
        unimplemented!()
    }

    /// Moderations
    ///
    /// Get moderations usage details for the organization.
    async fn usage_moderations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageModerationsQuery,
    ) -> types::UsageModerationsResponse {
        unimplemented!()
    }

    /// Vector stores
    ///
    /// Get vector stores usage details for the organization.
    async fn usage_vector_stores(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageVectorStoresQuery,
    ) -> types::UsageVectorStoresResponse {
        unimplemented!()
    }

    /// Web search calls
    ///
    /// Get web search calls usage details for the organization.
    async fn usage_web_search_calls(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::UsageWebSearchCallsQuery,
    ) -> types::UsageWebSearchCallsResponse {
        unimplemented!()
    }

    /// List users
    ///
    /// Lists all of the users in the organization.
    async fn list_users(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListUsersQuery,
    ) -> types::ListUsersResponse {
        unimplemented!()
    }

    /// Delete user
    ///
    /// Deletes a user from the organization.
    async fn delete_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
    ) -> types::DeleteUserResponse {
        unimplemented!()
    }

    /// Retrieve user
    ///
    /// Retrieves a user by their identifier.
    async fn retrieve_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
    ) -> types::RetrieveUserResponse {
        unimplemented!()
    }

    /// Modify user
    ///
    /// Modifies a user's role in the organization.
    async fn modify_user(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
        _body: types::ModifyUser,
    ) -> types::ModifyUserResponse {
        unimplemented!()
    }

    /// List user organization role assignments
    ///
    /// Lists the organization roles assigned to a user within the organization.
    async fn list_user_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
        _query: types::ListUserRoleAssignmentsQuery,
    ) -> types::ListUserRoleAssignmentsResponse {
        unimplemented!()
    }

    /// Assign organization role to user
    ///
    /// Assigns an organization role to a user within the organization.
    async fn assign_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _user_id: axum::extract::Path<String>,
        _body: types::AssignUserRole,
    ) -> types::AssignUserRoleResponse {
        unimplemented!()
    }

    /// Unassign organization role from user
    ///
    /// Unassigns an organization role from a user within the organization.
    async fn unassign_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignUserRolePath>,
    ) -> types::UnassignUserRoleResponse {
        unimplemented!()
    }

    /// Retrieve user organization role
    ///
    /// Retrieves an organization role assigned to a user.
    async fn retrieve_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveUserRolePath>,
    ) -> types::RetrieveUserRoleResponse {
        unimplemented!()
    }

    /// List project group role assignments
    ///
    /// Lists the project roles assigned to a group within a project.
    async fn list_project_group_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListProjectGroupRoleAssignmentsPath>,
        _query: types::ListProjectGroupRoleAssignmentsQuery,
    ) -> types::ListProjectGroupRoleAssignmentsResponse {
        unimplemented!()
    }

    /// Assign project role to group
    ///
    /// Assigns a project role to a group within a project.
    async fn assign_project_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::AssignProjectGroupRolePath>,
        _body: types::AssignProjectGroupRole,
    ) -> types::AssignProjectGroupRoleResponse {
        unimplemented!()
    }

    /// Unassign project role from group
    ///
    /// Unassigns a project role from a group within a project.
    async fn unassign_project_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignProjectGroupRolePath>,
    ) -> types::UnassignProjectGroupRoleResponse {
        unimplemented!()
    }

    /// Retrieve project group role
    ///
    /// Retrieves a project role assigned to a group.
    async fn retrieve_project_group_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectGroupRolePath>,
    ) -> types::RetrieveProjectGroupRoleResponse {
        unimplemented!()
    }

    /// List project roles
    ///
    /// Lists the roles configured for a project.
    async fn list_project_roles(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _query: types::ListProjectRolesQuery,
    ) -> types::ListProjectRolesResponse {
        unimplemented!()
    }

    /// Create project role
    ///
    /// Creates a custom role for a project.
    async fn create_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::CreateProjectRole,
    ) -> types::CreateProjectRoleResponse {
        unimplemented!()
    }

    /// Delete project role
    ///
    /// Deletes a custom role from a project.
    async fn delete_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteProjectRolePath>,
    ) -> types::DeleteProjectRoleResponse {
        unimplemented!()
    }

    /// Retrieve project role
    ///
    /// Retrieves a project role.
    async fn retrieve_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectRolePath>,
    ) -> types::RetrieveProjectRoleResponse {
        unimplemented!()
    }

    /// Update project role
    ///
    /// Updates an existing project role.
    async fn update_project_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateProjectRolePath>,
        _body: types::UpdateProjectRole,
    ) -> types::UpdateProjectRoleResponse {
        unimplemented!()
    }

    /// List project user role assignments
    ///
    /// Lists the project roles assigned to a user within a project.
    async fn list_project_user_role_assignments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListProjectUserRoleAssignmentsPath>,
        _query: types::ListProjectUserRoleAssignmentsQuery,
    ) -> types::ListProjectUserRoleAssignmentsResponse {
        unimplemented!()
    }

    /// Assign project role to user
    ///
    /// Assigns a project role to a user within a project.
    async fn assign_project_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::AssignProjectUserRolePath>,
        _body: types::AssignProjectUserRole,
    ) -> types::AssignProjectUserRoleResponse {
        unimplemented!()
    }

    /// Unassign project role from user
    ///
    /// Unassigns a project role from a user within a project.
    async fn unassign_project_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UnassignProjectUserRolePath>,
    ) -> types::UnassignProjectUserRoleResponse {
        unimplemented!()
    }

    /// Retrieve project user role
    ///
    /// Retrieves a project role assigned to a user.
    async fn retrieve_project_user_role(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveProjectUserRolePath>,
    ) -> types::RetrieveProjectUserRoleResponse {
        unimplemented!()
    }

    /// Create call
    ///
    /// Create a new Realtime API call over WebRTC and receive the SDP answer needed
    /// to complete the peer connection.
    async fn create_realtime_call_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeCallMultipart,
    ) -> types::CreateRealtimeCallMultipartResponse {
        unimplemented!()
    }

    /// Create call
    ///
    /// Create a new Realtime API call over WebRTC and receive the SDP answer needed
    /// to complete the peer connection.
    async fn create_realtime_call_sdp(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeCallSdp,
    ) -> types::CreateRealtimeCallSdpResponse {
        unimplemented!()
    }

    /// Accept call
    ///
    /// Accept an incoming SIP call and configure the realtime session that will
    /// handle it.
    async fn accept_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::AcceptRealtimeCall,
    ) -> types::AcceptRealtimeCallResponse {
        unimplemented!()
    }

    /// Hang up call
    ///
    /// End an active Realtime API call, whether it was initiated over SIP or
    /// WebRTC.
    async fn hangup_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
    ) -> types::HangupRealtimeCallResponse {
        unimplemented!()
    }

    /// Refer call
    ///
    /// Transfer an active SIP call to a new destination using the SIP REFER verb.
    async fn refer_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::ReferRealtimeCall,
    ) -> types::ReferRealtimeCallResponse {
        unimplemented!()
    }

    /// Reject call
    ///
    /// Decline an incoming SIP call by returning a SIP status code to the caller.
    async fn reject_realtime_call(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _call_id: axum::extract::Path<String>,
        _accept: types::Accept,
        _body: types::RejectRealtimeCall,
    ) -> types::RejectRealtimeCallResponse {
        unimplemented!()
    }

    /// Create client secret
    ///
    /// Create a Realtime client secret with an associated session configuration.
    ///
    /// Client secrets are short-lived tokens that can be passed to a client app,
    /// such as a web frontend or mobile client, which grants access to the Realtime API without
    /// leaking your main API key. You can configure a custom TTL for each client secret.
    ///
    /// You can also attach session configuration options to the client secret, which will be
    /// applied to any sessions created using that client secret, but these can also be overridden
    /// by the client connection.
    ///
    /// [Learn more about authentication with client secrets over WebRTC](https://developers.openai.com/api/docs/guides/realtime-webrtc).
    ///
    /// Returns the created client secret and the effective session object. The client secret is a string that looks like `ek_1234`.
    async fn create_realtime_client_secret(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeClientSecret,
    ) -> types::CreateRealtimeClientSecretResponse {
        unimplemented!()
    }

    /// Create session
    ///
    /// Create an ephemeral API token for use in client-side applications with the
    /// Realtime API. Can be configured with the same session parameters as the
    /// `session.update` client event.
    ///
    /// It responds with a session object, plus a `client_secret` key which contains
    /// a usable ephemeral API token that can be used to authenticate browser clients
    /// for the Realtime API.
    ///
    /// Returns the created Realtime session object, plus an ephemeral key.
    async fn create_realtime_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeSession,
    ) -> Result<types::RealtimeSessionCreateResponse, StatusCode> {
        unimplemented!()
    }

    /// Create transcription session
    ///
    /// Create an ephemeral API token for use in client-side applications with the
    /// Realtime API specifically for realtime transcriptions.
    /// Can be configured with the same session parameters as the `transcription_session.update` client event.
    ///
    /// It responds with a session object, plus a `client_secret` key which contains
    /// a usable ephemeral API token that can be used to authenticate browser clients
    /// for the Realtime API.
    ///
    /// Returns the created Realtime transcription session object, plus an ephemeral key.
    async fn create_realtime_transcription_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeTranscriptionSession,
    ) -> Result<types::RealtimeTranscriptionSessionCreateResponse, StatusCode> {
        unimplemented!()
    }

    /// Create translation client secret
    ///
    /// Create a Realtime translation client secret with an associated translation session configuration.
    ///
    /// Client secrets are short-lived tokens that can be passed to a client app,
    /// such as a web frontend or mobile client, which grants access to the Realtime
    /// Translation API without leaking your main API key. You can configure a custom
    /// TTL for each client secret.
    ///
    /// Returns the created client secret and the effective translation session object.
    /// The client secret is a string that looks like `ek_1234`.
    async fn create_realtime_translation_client_secret(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateRealtimeTranslationClientSecret,
    ) -> types::CreateRealtimeTranslationClientSecretResponse {
        unimplemented!()
    }

    /// Create a model response
    ///
    /// Creates a model response. Provide [text](https://developers.openai.com/api/docs/guides/text) or
    /// [image](https://developers.openai.com/api/docs/guides/images-vision) inputs to generate [text](https://developers.openai.com/api/docs/guides/text)
    /// or [JSON](https://developers.openai.com/api/docs/guides/structured-outputs) outputs. Have the model call
    /// your own [custom code](https://developers.openai.com/api/docs/guides/function-calling) or use built-in
    /// [tools](https://developers.openai.com/api/docs/guides/tools) like [web search](https://developers.openai.com/api/docs/guides/tools-web-search)
    /// or [file search](https://developers.openai.com/api/docs/guides/tools-file-search) to use your own data
    /// as input for the model's response.
    async fn create_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateResponseRequestBody,
    ) -> types::CreateResponseResponse {
        unimplemented!()
    }

    /// Delete a model response
    ///
    /// Deletes a model response with the given ID.
    async fn delete_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
    ) -> types::DeleteResponseResponse {
        unimplemented!()
    }

    /// Get a model response
    ///
    /// Retrieves a model response with the given ID.
    async fn get_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::GetResponseQuery,
        _accept: types::Accept,
    ) -> types::GetResponseResponse {
        unimplemented!()
    }

    /// Cancel a response
    ///
    /// Cancels a model response with the given ID. Only responses created with
    /// the `background` parameter set to `true` can be cancelled.
    /// [Learn more](https://developers.openai.com/api/docs/guides/background).
    async fn cancel_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
    ) -> types::CancelResponseResponse {
        unimplemented!()
    }

    /// List input items
    ///
    /// Returns a list of input items for a given response.
    async fn list_input_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::ListInputItemsQuery,
    ) -> types::ListInputItemsResponse {
        unimplemented!()
    }

    /// Create thread
    ///
    /// Create a thread.
    async fn create_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateThread,
    ) -> types::CreateThreadResponse {
        unimplemented!()
    }

    /// Create thread and run
    ///
    /// Create a thread and run it in one request.
    async fn create_thread_and_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateThreadAndRun,
    ) -> types::CreateThreadAndRunResponse {
        unimplemented!()
    }

    /// Delete thread
    ///
    /// Delete a thread.
    async fn delete_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::DeleteThreadHttpResponse {
        unimplemented!()
    }

    /// Retrieve thread
    ///
    /// Retrieves a thread.
    async fn get_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::GetThreadResponse {
        unimplemented!()
    }

    /// Modify thread
    ///
    /// Modifies a thread.
    async fn modify_thread(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _body: types::ModifyThread,
    ) -> types::ModifyThreadResponse {
        unimplemented!()
    }

    /// List messages
    ///
    /// Returns a list of messages for a given thread.
    async fn list_messages(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::ListMessagesQuery,
    ) -> types::ListMessagesHttpResponse {
        unimplemented!()
    }

    /// Create message
    ///
    /// Create a message.
    async fn create_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _body: types::CreateMessage,
    ) -> types::CreateMessageResponse {
        unimplemented!()
    }

    /// Delete message
    ///
    /// Deletes a message.
    async fn delete_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteMessagePath>,
    ) -> types::DeleteMessageHttpResponse {
        unimplemented!()
    }

    /// Retrieve message
    ///
    /// Retrieve a message.
    async fn get_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetMessagePath>,
    ) -> types::GetMessageResponse {
        unimplemented!()
    }

    /// Modify message
    ///
    /// Modifies a message.
    async fn modify_message(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ModifyMessagePath>,
        _body: types::ModifyMessage,
    ) -> types::ModifyMessageResponse {
        unimplemented!()
    }

    /// List runs
    ///
    /// Returns a list of runs belonging to a thread.
    async fn list_runs(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::ListRunsQuery,
    ) -> types::ListRunsHttpResponse {
        unimplemented!()
    }

    /// Create run
    ///
    /// Create a run.
    async fn create_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::CreateRunQuery,
        _accept: types::Accept,
        _body: types::CreateRun,
    ) -> types::CreateRunResponse {
        unimplemented!()
    }

    /// Retrieve run
    ///
    /// Retrieves a run.
    async fn get_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetRunPath>,
    ) -> types::GetRunResponse {
        unimplemented!()
    }

    /// Modify run
    ///
    /// Modifies a run.
    async fn modify_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ModifyRunPath>,
        _body: types::ModifyRun,
    ) -> types::ModifyRunResponse {
        unimplemented!()
    }

    /// Cancel a run
    ///
    /// Cancels a run that is `in_progress`.
    async fn cancel_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CancelRunPath>,
    ) -> types::CancelRunResponse {
        unimplemented!()
    }

    /// List run steps
    ///
    /// Returns a list of run steps belonging to a run.
    async fn list_run_steps(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListRunStepsPath>,
        _query: types::ListRunStepsQuery,
    ) -> types::ListRunStepsHttpResponse {
        unimplemented!()
    }

    /// Retrieve run step
    ///
    /// Retrieves a run step.
    async fn get_run_step(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetRunStepPath>,
        _query: types::GetRunStepQuery,
    ) -> types::GetRunStepResponse {
        unimplemented!()
    }

    /// Submit tool outputs to run
    ///
    /// When a run has the `status: "requires_action"` and `required_action.type` is `submit_tool_outputs`, this endpoint can be used to submit the outputs from the tool calls once they're all completed. All outputs must be submitted in a single request.
    async fn submit_tool_ouputs_to_run(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::SubmitToolOuputsToRunPath>,
        _accept: types::Accept,
        _body: types::SubmitToolOuputsToRun,
    ) -> types::SubmitToolOuputsToRunResponse {
        unimplemented!()
    }

    /// Create upload
    ///
    /// Creates an intermediate [Upload](https://developers.openai.com/api/reference/resources/uploads) object
    /// that you can add [Parts](https://developers.openai.com/api/reference/resources/uploads/subresources/parts) to.
    /// Currently, an Upload can accept at most 8 GB in total and expires after an
    /// hour after you create it.
    ///
    /// Once you complete the Upload, we will create a
    /// [File](https://developers.openai.com/api/reference/resources/files) object that contains all the parts
    /// you uploaded. This File is usable in the rest of our platform as a regular
    /// File object.
    ///
    /// For certain `purpose` values, the correct `mime_type` must be specified.
    /// Please refer to documentation for the
    /// [supported MIME types for your use case](https://developers.openai.com/api/docs/guides/tools-file-search#supported-files).
    ///
    /// For guidance on the proper filename extensions for each purpose, please
    /// follow the documentation on [creating a
    /// File](https://developers.openai.com/api/reference/resources/files/methods/create).
    ///
    /// Returns the Upload object with status `pending`.
    async fn create_upload(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateUpload,
    ) -> types::CreateUploadResponse {
        unimplemented!()
    }

    /// Cancel upload
    ///
    /// Cancels the Upload. No Parts may be added after an Upload is cancelled.
    ///
    /// Returns the Upload object with status `cancelled`.
    async fn cancel_upload(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _upload_id: axum::extract::Path<String>,
    ) -> types::CancelUploadResponse {
        unimplemented!()
    }

    /// Complete upload
    ///
    /// Completes the [Upload](https://developers.openai.com/api/reference/resources/uploads).
    ///
    /// Within the returned Upload object, there is a nested [File](https://developers.openai.com/api/reference/resources/files) object that is ready to use in the rest of the platform.
    ///
    /// You can specify the order of the Parts by passing in an ordered list of the Part IDs.
    ///
    /// The number of bytes uploaded upon completion must match the number of bytes initially specified when creating the Upload object. No Parts may be added after an Upload is completed.
    /// Returns the Upload object with status `completed`, including an additional `file` property containing the created usable File object.
    async fn complete_upload(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _upload_id: axum::extract::Path<String>,
        _body: types::CompleteUpload,
    ) -> types::CompleteUploadResponse {
        unimplemented!()
    }

    /// Add upload part
    ///
    /// Adds a [Part](https://developers.openai.com/api/reference/resources/uploads/subresources/parts) to an [Upload](https://developers.openai.com/api/reference/resources/uploads) object. A Part represents a chunk of bytes from the file you are trying to upload.
    ///
    /// Each Part can be at most 64 MB, and you can add Parts until you hit the Upload maximum of 8 GB.
    ///
    /// It is possible to add multiple Parts in parallel. You can decide the intended order of the Parts when you [complete the Upload](https://developers.openai.com/api/reference/resources/uploads/methods/complete).
    async fn add_upload_part(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _upload_id: axum::extract::Path<String>,
        _body: types::AddUploadPart,
    ) -> types::AddUploadPartResponse {
        unimplemented!()
    }

    /// List vector stores
    ///
    /// Returns a list of vector stores.
    async fn list_vector_stores(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVectorStoresQuery,
    ) -> types::ListVectorStoresHttpResponse {
        unimplemented!()
    }

    /// Create vector store
    ///
    /// Create a vector store.
    async fn create_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVectorStore,
    ) -> types::CreateVectorStoreResponse {
        unimplemented!()
    }

    /// Delete vector store
    ///
    /// Delete a vector store.
    async fn delete_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
    ) -> types::DeleteVectorStoreHttpResponse {
        unimplemented!()
    }

    /// Retrieve vector store
    ///
    /// Retrieves a vector store.
    async fn get_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
    ) -> types::GetVectorStoreResponse {
        unimplemented!()
    }

    /// Modify vector store
    ///
    /// Modifies a vector store.
    async fn modify_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::ModifyVectorStore,
    ) -> types::ModifyVectorStoreResponse {
        unimplemented!()
    }

    /// Create vector store file batch
    ///
    /// Create a vector store file batch.
    async fn create_vector_store_file_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::CreateVectorStoreFileBatch,
    ) -> types::CreateVectorStoreFileBatchResponse {
        unimplemented!()
    }

    /// Retrieve vector store file batch
    ///
    /// Retrieves a vector store file batch.
    async fn get_vector_store_file_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetVectorStoreFileBatchPath>,
    ) -> types::GetVectorStoreFileBatchResponse {
        unimplemented!()
    }

    /// Cancel vector store file batch
    ///
    /// Cancel a vector store file batch. This attempts to cancel the processing of files in this batch as soon as possible.
    async fn cancel_vector_store_file_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CancelVectorStoreFileBatchPath>,
    ) -> types::CancelVectorStoreFileBatchResponse {
        unimplemented!()
    }

    /// List vector store files in a batch
    ///
    /// Returns a list of vector store files in a batch.
    async fn list_files_in_vector_store_batch(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListFilesInVectorStoreBatchPath>,
        _query: types::ListFilesInVectorStoreBatchQuery,
    ) -> types::ListFilesInVectorStoreBatchResponse {
        unimplemented!()
    }

    /// List vector store files
    ///
    /// Returns a list of vector store files.
    async fn list_vector_store_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _query: types::ListVectorStoreFilesQuery,
    ) -> types::ListVectorStoreFilesHttpResponse {
        unimplemented!()
    }

    /// Create vector store file
    ///
    /// Create a vector store file by attaching a [File](https://developers.openai.com/api/reference/resources/files) to a [vector store](https://developers.openai.com/api/reference/resources/vector_stores).
    async fn create_vector_store_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::CreateVectorStoreFile,
    ) -> types::CreateVectorStoreFileResponse {
        unimplemented!()
    }

    /// Delete vector store file
    ///
    /// Delete a vector store file. This will remove the file from the vector store but the file itself will not be deleted. To delete the file, use the [delete file](https://developers.openai.com/api/reference/resources/files/methods/delete) endpoint.
    async fn delete_vector_store_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteVectorStoreFilePath>,
    ) -> types::DeleteVectorStoreFileHttpResponse {
        unimplemented!()
    }

    /// Retrieve vector store file
    ///
    /// Retrieves a vector store file.
    async fn get_vector_store_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetVectorStoreFilePath>,
    ) -> types::GetVectorStoreFileResponse {
        unimplemented!()
    }

    /// Update vector store file attributes
    ///
    /// Update attributes on a vector store file.
    async fn update_vector_store_file_attributes(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdateVectorStoreFileAttributesPath>,
        _body: types::UpdateVectorStoreFileAttributes,
    ) -> types::UpdateVectorStoreFileAttributesResponse {
        unimplemented!()
    }

    /// Retrieve vector store file content
    ///
    /// Retrieve the parsed contents of a vector store file.
    async fn retrieve_vector_store_file_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveVectorStoreFileContentPath>,
    ) -> types::RetrieveVectorStoreFileContentResponse {
        unimplemented!()
    }

    /// Search vector store
    ///
    /// Search a vector store for relevant chunks based on a query and file attributes filter.
    async fn search_vector_store(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vector_store_id: axum::extract::Path<String>,
        _body: types::SearchVectorStore,
    ) -> types::SearchVectorStoreResponse {
        unimplemented!()
    }

    /// Create a conversation
    ///
    /// Create a conversation.
    async fn create_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateConversation,
    ) -> types::CreateConversationResponse {
        unimplemented!()
    }

    /// Delete a conversation
    ///
    /// Delete a conversation. Items in the conversation will not be deleted.
    async fn delete_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
    ) -> types::DeleteConversationResponse {
        unimplemented!()
    }

    /// Retrieve a conversation
    ///
    /// Get a conversation
    async fn get_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
    ) -> types::GetConversationResponse {
        unimplemented!()
    }

    /// Update a conversation
    async fn update_conversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _conversation_id: axum::extract::Path<String>,
        _body: types::UpdateConversation,
    ) -> types::UpdateConversationResponse {
        unimplemented!()
    }

    /// Get safety case
    ///
    /// Get a safety case by ID.
    async fn getsafetycase(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _id: axum::extract::Path<types::GetsafetycasePath>,
    ) -> types::GetsafetycaseResponse {
        unimplemented!()
    }

    /// Get project safety alert
    ///
    /// Get a safety alert belonging to the authenticated API project.
    async fn getprojectsafetyalert(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _id: axum::extract::Path<types::GetprojectsafetyalertPath>,
    ) -> types::GetprojectsafetyalertResponse {
        unimplemented!()
    }

    /// List the external key configs registered on the user's organization
    async fn listtheexternalkeyconfigsregisteredontheuser_sorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListtheexternalkeyconfigsregisteredontheuserSorganizationQuery,
    ) -> Result<types::ListExternalKeysResource, StatusCode> {
        unimplemented!()
    }

    /// Add an external key config for an organization
    async fn addanexternalkeyconfigforanorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Addanexternalkeyconfigforanorganization,
    ) -> Result<types::ExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    /// Delete an external key config for the user's organization
    async fn deleteanexternalkeyconfigfortheuser_sorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_key_id: axum::extract::Path<String>,
    ) -> Result<types::ExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    /// Retrieve an external key registration
    ///
    /// Retrieve a stored external key registration for the user's organization.
    async fn retrieveanexternalkeyregistration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_key_id: axum::extract::Path<String>,
    ) -> Result<types::ExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    /// Validate an external key config for the user's organization
    async fn validateanexternalkeyconfigfortheuser_sorganization(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_key_id: axum::extract::Path<String>,
    ) -> Result<types::ValidateExternalKeyResource, StatusCode> {
        unimplemented!()
    }

    /// Download recording
    ///
    /// Get Live session content
    async fn download_live_recording(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::DownloadLiveRecordingPath>,
        _accept: types::Accept,
    ) -> types::DownloadLiveRecordingResponse {
        unimplemented!()
    }

    /// List Platform workload identity providers
    ///
    /// List OIDC providers in the authenticated Admin API key's organization.
    async fn list_platformworkloadidentityproviders(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListPlatformworkloadidentityprovidersQuery,
    ) -> Result<types::PlatformProviderListResource, StatusCode> {
        unimplemented!()
    }

    /// Create Platform workload identity provider
    ///
    /// Register an OIDC provider for keyless project service-account authentication.
    async fn create_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreatePlatformworkloadidentityprovider,
    ) -> Result<types::PlatformProvider, StatusCode> {
        unimplemented!()
    }

    /// Delete Platform workload identity provider
    ///
    /// Delete a provider after deleting all its federation rules.
    async fn delete_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::DeletePlatformworkloadidentityproviderPath,
        >,
    ) -> Result<types::PlatformProviderDeletedResource, StatusCode> {
        unimplemented!()
    }

    /// Retrieve Platform workload identity provider
    ///
    /// Retrieve an OIDC provider in the authenticated organization.
    async fn retrieve_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::RetrievePlatformworkloadidentityproviderPath,
        >,
    ) -> Result<types::PlatformProvider, StatusCode> {
        unimplemented!()
    }

    /// Update Platform workload identity provider
    ///
    /// Update supplied provider fields, preserving omitted fields.
    async fn update_platformworkloadidentityprovider(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::UpdatePlatformworkloadidentityproviderPath,
        >,
        _body: types::UpdatePlatformworkloadidentityprovider,
    ) -> Result<types::PlatformProvider, StatusCode> {
        unimplemented!()
    }

    /// List Platform workload identity federation rules
    ///
    /// List the provider's federation rules to project service accounts.
    async fn list_platformworkloadidentityfederationrules(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::ListPlatformworkloadidentityfederationrulesPath,
        >,
        _query: types::ListPlatformworkloadidentityfederationrulesQuery,
    ) -> Result<types::PlatformFederationRuleListResource, StatusCode> {
        unimplemented!()
    }

    /// Create Platform workload identity federation rule
    ///
    /// Bind verified token attributes to an existing project service account.
    async fn create_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _workload_identity_provider_id: axum::extract::Path<
            types::CreatePlatformworkloadidentityfederationrulePath,
        >,
        _body: types::CreatePlatformworkloadidentityfederationrule,
    ) -> Result<types::PlatformFederationRule, StatusCode> {
        unimplemented!()
    }

    /// Delete Platform workload identity federation rule
    ///
    /// Delete a federation rule to a project service account.
    async fn delete_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeletePlatformworkloadidentityfederationrulePath>,
    ) -> Result<types::PlatformFederationRuleDeletedResource, StatusCode> {
        unimplemented!()
    }

    /// Retrieve Platform workload identity federation rule
    ///
    /// Retrieve a federation rule owned by the authenticated organization and provider.
    async fn retrieve_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrievePlatformworkloadidentityfederationrulePath>,
    ) -> Result<types::PlatformFederationRule, StatusCode> {
        unimplemented!()
    }

    /// Update Platform workload identity federation rule
    ///
    /// Update supplied matcher, permission, metadata, or enabled fields.
    async fn update_platformworkloadidentityfederationrule(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::UpdatePlatformworkloadidentityfederationrulePath>,
        _body: types::UpdatePlatformworkloadidentityfederationrule,
    ) -> Result<types::PlatformFederationRule, StatusCode> {
        unimplemented!()
    }

    /// Decisions
    ///
    /// Get Decisions API usage details for the organization.
    async fn organization_decisionsusage(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::OrganizationDecisionsusageQuery,
    ) -> types::OrganizationDecisionsusageResponse {
        unimplemented!()
    }

    /// List external storage configurations
    ///
    /// List the organization's customer-managed external storage configurations.
    async fn listexternalstorageconfigurations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListexternalstorageconfigurationsQuery,
    ) -> types::ListexternalstorageconfigurationsResponse {
        unimplemented!()
    }

    /// Create an external storage configuration
    ///
    /// Register one customer-managed external storage configuration.
    async fn createanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Createanexternalstorageconfiguration,
    ) -> types::CreateanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    /// Delete an external storage configuration
    ///
    /// Disconnect a customer-managed external storage configuration. Removing the project's last configuration restores organization-default retention if customer-managed retention was active. Repeating a deletion also completes any interrupted retention update. Cloud storage is unchanged.
    async fn deleteanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_storage_id: axum::extract::Path<String>,
    ) -> types::DeleteanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    /// Get an external storage configuration
    ///
    /// Get one customer-managed external storage configuration.
    async fn getanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_storage_id: axum::extract::Path<String>,
    ) -> types::GetanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    /// Validate an external storage configuration
    ///
    /// Validate one customer-managed external storage configuration.
    async fn validateanexternalstorageconfiguration(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _external_storage_id: axum::extract::Path<String>,
    ) -> types::ValidateanexternalstorageconfigurationResponse {
        unimplemented!()
    }

    /// Delete organization spend limit
    ///
    /// Delete the organization's hard spend limit.
    async fn deleteorganizationspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::DeleteorganizationspendlimitResponse {
        unimplemented!()
    }

    /// Get organization spend limit
    ///
    /// Get the organization's hard spend limit.
    async fn getorganizationspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::GetorganizationspendlimitResponse {
        unimplemented!()
    }

    /// Update organization spend limit
    ///
    /// Create or replace the organization's hard spend limit.
    async fn updateorganizationspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Updateorganizationspendlimit,
    ) -> types::UpdateorganizationspendlimitResponse {
        unimplemented!()
    }

    /// Delete project spend limit
    ///
    /// Delete a project's hard spend limit.
    async fn deleteprojectspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::DeleteprojectspendlimitResponse {
        unimplemented!()
    }

    /// Get project spend limit
    ///
    /// Get a project's hard spend limit.
    async fn getprojectspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> types::GetprojectspendlimitResponse {
        unimplemented!()
    }

    /// Update project spend limit
    ///
    /// Create or replace a project's hard spend limit.
    async fn updateprojectspendlimit(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::Updateprojectspendlimit,
    ) -> types::UpdateprojectspendlimitResponse {
        unimplemented!()
    }

    /// Retrieve project service tier settings
    ///
    /// Retrieve the configured default and enabled service tiers for a project.
    async fn retrieveprojectservicetiersettings(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
    ) -> Result<types::ProjectServiceTierSettingsResource, StatusCode> {
        unimplemented!()
    }

    /// Update project service tier settings
    ///
    /// Update the default or enabled service tiers atomically. Supply at least one field. Omitted fields keep their current values.
    async fn updateprojectservicetiersettings(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _project_id: axum::extract::Path<String>,
        _body: types::Updateprojectservicetiersettings,
    ) -> Result<types::ProjectServiceTierSettingsResource, StatusCode> {
        unimplemented!()
    }

    /// Create an API key for a service account
    ///
    /// Creates an API key for a service account in the project.
    async fn createan_ap_ikeyforaserviceaccount(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::CreateanApIkeyforaserviceaccountPath>,
        _body: types::CreateanApIkeyforaserviceaccount,
    ) -> types::CreateanApIkeyforaserviceaccountResponse {
        unimplemented!()
    }

    /// Create content provenance check
    ///
    /// Check whether an image or audio file contains known OpenAI provenance signals. [Learn more about content provenance](https://developers.openai.com/api/docs/guides/content-provenance).
    ///
    /// If `not_detected`, it means the tool did not find supported signals in the uploaded file. The content could still have been generated by OpenAI if the metadata was stripped or has evidence of tampering, the watermark was degraded, it comes from a legacy generation model, or it was created before provenance signals were available. Content could also still be AI-generated by another company's model, which the tool currently does not detect.
    async fn createcontentprovenancecheck(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Createcontentprovenancecheck,
    ) -> types::CreatecontentprovenancecheckResponse {
        unimplemented!()
    }

    /// List videos
    ///
    /// List recently generated videos for the current project.
    async fn list_videos(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVideosQuery,
    ) -> types::ListVideosResponse {
        unimplemented!()
    }

    /// Create a video
    ///
    /// Create a new video generation job from a prompt and optional reference assets.
    async fn create_video_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoMultipart,
    ) -> types::CreateVideoMultipartResponse {
        unimplemented!()
    }

    /// Create a video
    ///
    /// Create a new video generation job from a prompt and optional reference assets.
    async fn create_video_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoJson,
    ) -> types::CreateVideoJsonResponse {
        unimplemented!()
    }

    /// Create a character
    ///
    /// Create a character from an uploaded video.
    async fn create_video_character(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoCharacter,
    ) -> types::CreateVideoCharacterResponse {
        unimplemented!()
    }

    /// Retrieve a character
    ///
    /// Fetch a character.
    async fn get_video_character(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _character_id: axum::extract::Path<String>,
    ) -> types::GetVideoCharacterResponse {
        unimplemented!()
    }

    /// Create a video edit
    ///
    /// Create a new video generation job by editing a source video or existing generated video.
    async fn create_video_edit_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoEditMultipart,
    ) -> types::CreateVideoEditMultipartResponse {
        unimplemented!()
    }

    /// Create a video edit
    ///
    /// Create a new video generation job by editing a source video or existing generated video.
    async fn create_video_edit_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoEditJson,
    ) -> types::CreateVideoEditJsonResponse {
        unimplemented!()
    }

    /// Create a video extension
    ///
    /// Create an extension of a completed video.
    async fn create_video_extend_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoExtendMultipart,
    ) -> types::CreateVideoExtendMultipartResponse {
        unimplemented!()
    }

    /// Create a video extension
    ///
    /// Create an extension of a completed video.
    async fn create_video_extend_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVideoExtendJson,
    ) -> types::CreateVideoExtendJsonResponse {
        unimplemented!()
    }

    /// Delete a video
    ///
    /// Permanently delete a completed or failed video and its stored assets.
    async fn delete_video(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
    ) -> types::DeleteVideoResponse {
        unimplemented!()
    }

    /// Retrieve a video
    ///
    /// Fetch the latest metadata for a generated video.
    async fn get_video(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
    ) -> types::GetVideoResponse {
        unimplemented!()
    }

    /// Download video content
    ///
    /// Download the generated video bytes or a derived preview asset.
    ///
    /// Streams the rendered video content for the specified video job.
    async fn retrieve_video_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
        _query: types::RetrieveVideoContentQuery,
        _accept: types::Accept,
    ) -> types::RetrieveVideoContentResponse {
        unimplemented!()
    }

    /// Create a video remix
    ///
    /// Create a remix of a completed video using a refreshed prompt.
    async fn create_video_remix_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
        _body: types::CreateVideoRemixMultipart,
    ) -> types::CreateVideoRemixMultipartResponse {
        unimplemented!()
    }

    /// Create a video remix
    ///
    /// Create a remix of a completed video using a refreshed prompt.
    async fn create_video_remix_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _video_id: axum::extract::Path<String>,
        _body: types::CreateVideoRemixJson,
    ) -> types::CreateVideoRemixJsonResponse {
        unimplemented!()
    }

    /// Get input token counts
    ///
    /// Returns input token counts of the request.
    ///
    /// Returns an object with `object` set to `response.input_tokens` and an `input_tokens` count.
    async fn getinputtokencounts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Getinputtokencounts,
    ) -> types::GetinputtokencountsResponse {
        unimplemented!()
    }

    /// Compact conversation
    ///
    /// Compact a conversation. Returns a compacted response object.
    ///
    /// Learn when and how to compact long-running conversations in the [conversation state guide](https://developers.openai.com/api/docs/guides/conversation-state#managing-the-context-window). For ZDR-compatible compaction details, see [Compaction (advanced)](https://developers.openai.com/api/docs/guides/conversation-state#compaction-advanced).
    async fn compactconversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::Compactconversation,
    ) -> types::CompactconversationResponse {
        unimplemented!()
    }

    /// List Skills
    ///
    /// List all skills for the current project.
    async fn list_skills(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListSkillsQuery,
    ) -> types::ListSkillsResponse {
        unimplemented!()
    }

    /// Create Skill
    ///
    /// Create a new skill.
    async fn create_skill_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateSkillMultipart,
    ) -> types::CreateSkillMultipartResponse {
        unimplemented!()
    }

    /// Create Skill
    ///
    /// Create a new skill.
    async fn create_skill_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateSkillJson,
    ) -> types::CreateSkillJsonResponse {
        unimplemented!()
    }

    /// Delete Skill
    ///
    /// Delete a skill by its ID.
    async fn delete_skill(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
    ) -> types::DeleteSkillResponse {
        unimplemented!()
    }

    /// Get Skill
    ///
    /// Get a skill by its ID.
    async fn get_skill(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
    ) -> types::GetSkillResponse {
        unimplemented!()
    }

    /// Update Skill Default Version
    ///
    /// Update the default version pointer for a skill.
    async fn update_skill_default_version(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _body: types::UpdateSkillDefaultVersion,
    ) -> types::UpdateSkillDefaultVersionResponse {
        unimplemented!()
    }

    /// Get Skill Content
    ///
    /// Download a skill zip bundle by its ID.
    async fn get_skill_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _accept: types::Accept,
    ) -> types::GetSkillContentResponse {
        unimplemented!()
    }

    /// List Skill Versions
    ///
    /// List skill versions for a skill.
    async fn list_skill_versions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _query: types::ListSkillVersionsQuery,
    ) -> types::ListSkillVersionsResponse {
        unimplemented!()
    }

    /// Create Skill Version
    ///
    /// Create a new immutable skill version.
    async fn create_skill_version_multipart(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _body: types::CreateSkillVersionMultipart,
    ) -> types::CreateSkillVersionMultipartResponse {
        unimplemented!()
    }

    /// Create Skill Version
    ///
    /// Create a new immutable skill version.
    async fn create_skill_version_json(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _skill_id: axum::extract::Path<String>,
        _body: types::CreateSkillVersionJson,
    ) -> types::CreateSkillVersionJsonResponse {
        unimplemented!()
    }

    /// Delete Skill Version
    ///
    /// Delete a skill version.
    async fn delete_skill_version(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteSkillVersionPath>,
    ) -> types::DeleteSkillVersionResponse {
        unimplemented!()
    }

    /// Get Skill Version
    ///
    /// Get a specific skill version.
    async fn get_skill_version(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetSkillVersionPath>,
    ) -> types::GetSkillVersionResponse {
        unimplemented!()
    }

    /// Get Skill Version Content
    ///
    /// Download a skill version zip bundle.
    async fn get_skill_version_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetSkillVersionContentPath>,
        _accept: types::Accept,
    ) -> types::GetSkillVersionContentResponse {
        unimplemented!()
    }

    /// Cancel a ChatKit session
    ///
    /// Cancel an active ChatKit session and return its most recent metadata.
    ///
    /// Cancelling prevents new requests from using the issued client secret.
    async fn cancel_chat_session_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<String>,
    ) -> types::CancelChatSessionMethodResponse {
        unimplemented!()
    }

    /// Create a ChatKit session
    ///
    /// Create a ChatKit session.
    async fn create_chat_session_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateChatSessionMethod,
    ) -> types::CreateChatSessionMethodResponse {
        unimplemented!()
    }

    /// List ChatKit thread items
    ///
    /// List items that belong to a ChatKit thread.
    async fn list_thread_items_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
        _query: types::ListThreadItemsMethodQuery,
    ) -> types::ListThreadItemsMethodResponse {
        unimplemented!()
    }

    /// Delete a ChatKit thread
    ///
    /// Delete a ChatKit thread along with its items and stored attachments.
    async fn delete_thread_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::DeleteThreadMethodResponse {
        unimplemented!()
    }

    /// Retrieve a ChatKit thread
    ///
    /// Retrieve a ChatKit thread by its identifier.
    async fn get_thread_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _thread_id: axum::extract::Path<String>,
    ) -> types::GetThreadMethodResponse {
        unimplemented!()
    }

    /// List ChatKit threads
    ///
    /// List ChatKit threads with optional pagination and user filters.
    async fn list_threads_method(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListThreadsMethodQuery,
    ) -> types::ListThreadsMethodResponse {
        unimplemented!()
    }

    /// Create a decision
    ///
    /// Use this endpoint to quickly answer classification or scoring questions about some input. You can ask multiple questions in one request.
    async fn create_decision(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateDecision,
    ) -> Result<types::DecisionResponse, StatusCode> {
        unimplemented!()
    }

    /// List automations
    ///
    /// Lists project-owned automations, optionally filtered by target session.
    async fn list_agent_automations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentAutomationsQuery,
    ) -> types::ListAgentAutomationsResponse {
        unimplemented!()
    }

    /// Create an automation
    ///
    /// Saves an active automation without invoking it immediately.
    async fn create_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAgentAutomation,
    ) -> types::CreateAgentAutomationResponse {
        unimplemented!()
    }

    /// Delete an automation
    ///
    /// Deletes the automation and prevents future invocations without deleting its target session.
    async fn delete_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::DeleteAgentAutomationPath>,
    ) -> types::DeleteAgentAutomationResponse {
        unimplemented!()
    }

    /// Get an automation
    ///
    /// Retrieves a project-owned automation.
    async fn get_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::GetAgentAutomationPath>,
    ) -> types::GetAgentAutomationResponse {
        unimplemented!()
    }

    /// Update an automation
    ///
    /// Updates supplied fields; target and metadata replace the whole field.
    async fn update_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::UpdateAgentAutomationPath>,
        _body: types::UpdateAgentAutomation,
    ) -> types::UpdateAgentAutomationResponse {
        unimplemented!()
    }

    /// Pause an automation
    ///
    /// Pauses future scheduled delivery without stopping an active session.
    async fn pause_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::PauseAgentAutomationPath>,
    ) -> types::PauseAgentAutomationResponse {
        unimplemented!()
    }

    /// Resume an automation
    ///
    /// Resumes scheduled delivery; one-time automations without a pending invocation require a future run_at.
    async fn resume_agent_automation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::ResumeAgentAutomationPath>,
    ) -> types::ResumeAgentAutomationResponse {
        unimplemented!()
    }

    /// List automation invocations
    ///
    /// Lists delivery records for a project-owned automation.
    async fn list_agent_automation_invocations(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::ListAgentAutomationInvocationsPath>,
        _query: types::ListAgentAutomationInvocationsQuery,
    ) -> types::ListAgentAutomationInvocationsResponse {
        unimplemented!()
    }

    /// Invoke an automation
    ///
    /// Queues a manual delivery without changing the saved schedule.
    async fn create_agent_automation_invocation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _automation_id: axum::extract::Path<types::CreateAgentAutomationInvocationPath>,
    ) -> types::CreateAgentAutomationInvocationResponse {
        unimplemented!()
    }

    /// Get an automation invocation
    ///
    /// Retrieves a delivery record for a project-owned automation.
    async fn get_agent_automation_invocation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::GetAgentAutomationInvocationPath>,
    ) -> types::GetAgentAutomationInvocationResponse {
        unimplemented!()
    }

    /// List agent environments
    ///
    /// Lists OpenAI-hosted environments owned by the authenticated principal. Requires access to the prewarming beta.
    async fn list_agent_environments(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentEnvironmentsQuery,
    ) -> types::ListAgentEnvironmentsResponse {
        unimplemented!()
    }

    /// Create an agent environment
    ///
    /// Creates an OpenAI-hosted environment before creating a session. Requires access to the prewarming beta.
    /// Request header: `idempotency-key` (optional).
    async fn create_agent_environment(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::CreateAgentEnvironmentHeaders,
        _body: types::CreateAgentEnvironment,
    ) -> types::CreateAgentEnvironmentResponse {
        unimplemented!()
    }

    /// Retrieve an agent environment
    ///
    /// Retrieves an execution environment's connection status and safe installed metadata. See [environment lifecycle](https://developers.openai.com/api/docs/guides/agents-api/environments/lifecycle).
    async fn retrieve_agent_environment(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_id: axum::extract::Path<types::RetrieveAgentEnvironmentPath>,
    ) -> types::RetrieveAgentEnvironmentResponse {
        unimplemented!()
    }

    /// List agent environment files
    ///
    /// Lists live files on a connected execution environment with optional directory filtering and opaque cursor pagination. See [environment files](https://developers.openai.com/api/docs/guides/agents-api/environments/files).
    async fn list_agent_environment_files(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_id: axum::extract::Path<types::ListAgentEnvironmentFilesPath>,
        _query: types::ListAgentEnvironmentFilesQuery,
    ) -> types::ListAgentEnvironmentFilesResponse {
        unimplemented!()
    }

    /// Write an agent environment file
    ///
    /// Copies inline bytes or a Files API file into a connected execution environment, replacing an existing regular file at the same path. Upload between turns and wait for success before starting the next turn. See [environment files](https://developers.openai.com/api/docs/guides/agents-api/environments/files).
    async fn create_agent_environment_file(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_id: axum::extract::Path<types::CreateAgentEnvironmentFilePath>,
        _body: types::CreateAgentEnvironmentFile,
    ) -> types::CreateAgentEnvironmentFileResponse {
        unimplemented!()
    }

    /// List session subagents
    ///
    /// Lists subagents in a session, including nested and closed subagents. See [subagent workflows](https://developers.openai.com/api/docs/guides/agents-api/multi-agent).
    async fn list_agent_session_subagents(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionSubagentsPath>,
        _query: types::ListAgentSessionSubagentsQuery,
    ) -> types::ListAgentSessionSubagentsResponse {
        unimplemented!()
    }

    /// Retrieve a session subagent
    ///
    /// Retrieves a subagent belonging to this session. See [subagent workflows](https://developers.openai.com/api/docs/guides/agents-api/multi-agent).
    async fn retrieve_agent_session_subagent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionSubagentPath>,
    ) -> types::RetrieveAgentSessionSubagentResponse {
        unimplemented!()
    }

    /// List subagent items
    ///
    /// Lists this subagent's own items across all of its turns. See [subagent workflows](https://developers.openai.com/api/docs/guides/agents-api/multi-agent).
    async fn list_agent_session_subagent_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionSubagentItemsPath>,
        _query: types::ListAgentSessionSubagentItemsQuery,
    ) -> types::ListAgentSessionSubagentItemsResponse {
        unimplemented!()
    }

    /// List subagent turns
    ///
    /// Lists all turns of this subagent, including turns after a resume. See [subagent workflows](https://developers.openai.com/api/docs/guides/agents-api/multi-agent).
    async fn list_agent_session_subagent_turns(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionSubagentTurnsPath>,
        _query: types::ListAgentSessionSubagentTurnsQuery,
    ) -> types::ListAgentSessionSubagentTurnsResponse {
        unimplemented!()
    }

    /// Retrieve a subagent turn
    ///
    /// Retrieves a turn belonging to this subagent. See [subagent workflows](https://developers.openai.com/api/docs/guides/agents-api/multi-agent).
    async fn retrieve_agent_session_subagent_turn(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionSubagentTurnPath>,
    ) -> types::RetrieveAgentSessionSubagentTurnResponse {
        unimplemented!()
    }

    /// List subagent turn items
    ///
    /// Lists items belonging to one turn of this subagent. See [subagent workflows](https://developers.openai.com/api/docs/guides/agents-api/multi-agent).
    async fn list_agent_session_subagent_turn_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionSubagentTurnItemsPath>,
        _query: types::ListAgentSessionSubagentTurnItemsQuery,
    ) -> types::ListAgentSessionSubagentTurnItemsResponse {
        unimplemented!()
    }

    /// List agents
    ///
    /// Lists reusable agents in the current project. See [agent configuration](https://developers.openai.com/api/docs/guides/agents-api/configuration).
    async fn list_agents(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentsQuery,
    ) -> types::ListAgentsResponse {
        unimplemented!()
    }

    /// Create an agent
    ///
    /// Creates a reusable agent without storing credentials. See [agent configuration](https://developers.openai.com/api/docs/guides/agents-api/configuration).
    async fn create_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAgent,
    ) -> types::CreateAgentResponse {
        unimplemented!()
    }

    /// Delete an agent
    ///
    /// Deletes a reusable agent. See [agent configuration](https://developers.openai.com/api/docs/guides/agents-api/configuration).
    async fn delete_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _agent_id: axum::extract::Path<types::DeleteAgentPath>,
    ) -> types::DeleteAgentResponse {
        unimplemented!()
    }

    /// Retrieve an agent
    ///
    /// Retrieves a reusable agent by ID. See [agent configuration](https://developers.openai.com/api/docs/guides/agents-api/configuration).
    async fn retrieve_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _agent_id: axum::extract::Path<types::RetrieveAgentPath>,
    ) -> types::RetrieveAgentResponse {
        unimplemented!()
    }

    /// Update an agent
    ///
    /// Updates a reusable agent. See [agent configuration](https://developers.openai.com/api/docs/guides/agents-api/configuration).
    async fn update_agent(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _agent_id: axum::extract::Path<types::UpdateAgentPath>,
        _body: types::UpdateAgent,
    ) -> types::UpdateAgentResponse {
        unimplemented!()
    }

    /// List agent environment templates
    ///
    /// Lists reusable environment templates without returning confidential values. See [reusing a hosted setup](https://developers.openai.com/api/docs/guides/agents-api/tools#reuse-a-hosted-plugin-setup).
    async fn list_agent_environment_templates(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentEnvironmentTemplatesQuery,
    ) -> types::ListAgentEnvironmentTemplatesResponse {
        unimplemented!()
    }

    /// Create an agent environment template
    ///
    /// Creates reusable environment configuration without returning confidential setup commands or environment values. See [reusing a hosted setup](https://developers.openai.com/api/docs/guides/agents-api/tools#reuse-a-hosted-plugin-setup).
    async fn create_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateAgentEnvironmentTemplate,
    ) -> types::CreateAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    /// Delete an agent environment template
    ///
    /// Deletes reusable environment configuration and all confidential template inputs. See [reusing a hosted setup](https://developers.openai.com/api/docs/guides/agents-api/tools#reuse-a-hosted-plugin-setup).
    async fn delete_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_template_id: axum::extract::Path<types::DeleteAgentEnvironmentTemplatePath>,
    ) -> types::DeleteAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    /// Retrieve an agent environment template
    ///
    /// Retrieves reusable environment configuration without returning confidential values. See [reusing a hosted setup](https://developers.openai.com/api/docs/guides/agents-api/tools#reuse-a-hosted-plugin-setup).
    async fn retrieve_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_template_id: axum::extract::Path<types::RetrieveAgentEnvironmentTemplatePath>,
    ) -> types::RetrieveAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    /// Update an agent environment template
    ///
    /// Updates reusable environment configuration without returning confidential values. See [reusing a hosted setup](https://developers.openai.com/api/docs/guides/agents-api/tools#reuse-a-hosted-plugin-setup).
    async fn update_agent_environment_template(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _environment_template_id: axum::extract::Path<types::UpdateAgentEnvironmentTemplatePath>,
        _body: types::UpdateAgentEnvironmentTemplate,
    ) -> types::UpdateAgentEnvironmentTemplateResponse {
        unimplemented!()
    }

    /// List agent sessions
    ///
    /// Lists managed agent sessions using ID-based pagination and the requested sort order. See [managing sessions](https://developers.openai.com/api/docs/guides/agents-api/sessions/manage).
    async fn list_agent_sessions(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListAgentSessionsQuery,
    ) -> types::ListAgentSessionsResponse {
        unimplemented!()
    }

    /// Create an agent session
    ///
    /// Creates a managed agent session, optionally submits initial input, and returns the session or streams its events when stream is true. See [running sessions](https://developers.openai.com/api/docs/guides/agents-api/sessions).
    async fn create_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _accept: types::Accept,
        _body: types::CreateAgentSession,
    ) -> types::CreateAgentSessionResponse {
        unimplemented!()
    }

    /// Delete an agent session
    ///
    /// Removes a managed agent session from the public API and returns a deletion confirmation. If backend execution has ended, deletion can cancel a still-open public turn and abandon unpublished outputs. Running execution must be cancelled first. Physical cleanup may continue asynchronously. See [managing sessions](https://developers.openai.com/api/docs/guides/agents-api/sessions/manage).
    async fn delete_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::DeleteAgentSessionPath>,
    ) -> types::DeleteAgentSessionResponse {
        unimplemented!()
    }

    /// Retrieve an agent session
    ///
    /// Retrieves the current state of a managed agent session. See [managing sessions](https://developers.openai.com/api/docs/guides/agents-api/sessions/manage).
    async fn retrieve_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::RetrieveAgentSessionPath>,
    ) -> types::RetrieveAgentSessionResponse {
        unimplemented!()
    }

    /// Update an agent session
    ///
    /// Updates session tools, vaults, metadata, model, reasoning effort, service tier, or the default prompt cache lifetime. Model settings apply to subsequent turns. Omitted fields are unchanged. See [managing sessions](https://developers.openai.com/api/docs/guides/agents-api/sessions/manage).
    async fn update_agent_session(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::UpdateAgentSessionPath>,
        _body: types::UpdateAgentSession,
    ) -> types::UpdateAgentSessionResponse {
        unimplemented!()
    }

    /// List agent session artifacts
    ///
    /// Lists immutable artifacts published by completed hosted session turns. See [session artifacts](https://developers.openai.com/api/docs/guides/agents-api/environments/files#openai-hosted-artifacts).
    async fn list_agent_session_artifacts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionArtifactsPath>,
        _query: types::ListAgentSessionArtifactsQuery,
    ) -> types::ListAgentSessionArtifactsResponse {
        unimplemented!()
    }

    /// Delete an agent session artifact
    ///
    /// Deletes an immutable session artifact without deleting its live environment file or original Files API object. See [session artifacts](https://developers.openai.com/api/docs/guides/agents-api/environments/files#openai-hosted-artifacts).
    async fn delete_agent_session_artifact(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteAgentSessionArtifactPath>,
    ) -> types::DeleteAgentSessionArtifactResponse {
        unimplemented!()
    }

    /// Retrieve an agent session artifact
    ///
    /// Retrieves immutable metadata for one durable session artifact. See [session artifacts](https://developers.openai.com/api/docs/guides/agents-api/environments/files#openai-hosted-artifacts).
    async fn retrieve_agent_session_artifact(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionArtifactPath>,
    ) -> types::RetrieveAgentSessionArtifactResponse {
        unimplemented!()
    }

    /// Retrieve agent session artifact content
    ///
    /// Downloads immutable session artifact bytes after the execution environment expires. See [session artifacts](https://developers.openai.com/api/docs/guides/agents-api/environments/files#openai-hosted-artifacts).
    async fn retrieve_agent_session_artifact_content(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionArtifactContentPath>,
        _accept: types::Accept,
    ) -> types::RetrieveAgentSessionArtifactContentResponse {
        unimplemented!()
    }

    /// Stream agent session events
    ///
    /// Streams live events for an agent session. See [session events](https://developers.openai.com/api/docs/guides/agents-api/sessions/events).
    async fn list_agent_session_events(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionEventsPath>,
        _query: types::ListAgentSessionEventsQuery,
        _accept: types::Accept,
    ) -> types::ListAgentSessionEventsResponse {
        unimplemented!()
    }

    /// Create agent session input events
    ///
    /// Submits message, cancellation, tool-result, or computer-use approval-response events to a managed agent session. Cancellation can recover a still-open turn whose backend execution has ended by marking it cancelled and abandoning unpublished outputs. Saved results, published files, and existing terminal outcomes are preserved. HTTP 202 confirms acceptance, not durable completion. See [session events](https://developers.openai.com/api/docs/guides/agents-api/sessions/events).
    /// Request header: `idempotency-key` (optional).
    async fn create_agent_session_events(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::CreateAgentSessionEventsPath>,
        _headers: types::CreateAgentSessionEventsHeaders,
        _body: types::CreateAgentSessionEvents,
    ) -> types::CreateAgentSessionEventsResponse {
        unimplemented!()
    }

    /// List agent session items
    ///
    /// Lists items produced by the session's root agent, including its interactions with subagents. Each subagent has its own item history. See [inspecting agent output](https://developers.openai.com/api/docs/guides/agents-api/observability).
    async fn list_agent_session_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionItemsPath>,
        _query: types::ListAgentSessionItemsQuery,
    ) -> types::ListAgentSessionItemsResponse {
        unimplemented!()
    }

    /// List agent session traces
    ///
    /// Lists published root-turn traces as OTLP JSON, ordered by turn creation time and ID. Unpublished traces are skipped. Each page returns data available when read; it does not wait for late traces. Pages may contain fewer traces than requested to fit the 16 MiB response limit. When `has_more` is true, pass `last_id` as `after` to continue. If the first trace exceeds 16 MiB before conversion or cannot fit on a page by itself, the API returns a `trace_too_large` error.
    async fn list_agent_session_traces(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionTracesPath>,
        _query: types::ListAgentSessionTracesQuery,
    ) -> types::ListAgentSessionTracesResponse {
        unimplemented!()
    }

    /// List agent session turns
    ///
    /// Lists turns by creation time and turn ID. The after cursor is exclusive in the selected order. See [session turns](https://developers.openai.com/api/docs/guides/agents-api/sessions/manage#inspect-session-turns).
    async fn list_agent_session_turns(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _session_id: axum::extract::Path<types::ListAgentSessionTurnsPath>,
        _query: types::ListAgentSessionTurnsQuery,
    ) -> types::ListAgentSessionTurnsResponse {
        unimplemented!()
    }

    /// Retrieve an agent session turn
    ///
    /// Retrieves a turn's current status, timestamps, usage, and error. Returns 404 if the turn does not belong to the session. See [session turns](https://developers.openai.com/api/docs/guides/agents-api/sessions/manage#inspect-session-turns).
    async fn retrieve_agent_session_turn(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveAgentSessionTurnPath>,
    ) -> types::RetrieveAgentSessionTurnResponse {
        unimplemented!()
    }

    /// List agent session turn items
    ///
    /// Lists items belonging to one root-agent turn, including its interactions with subagents. See [inspecting agent output](https://developers.openai.com/api/docs/guides/agents-api/observability).
    async fn list_agent_session_turn_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::ListAgentSessionTurnItemsPath>,
        _query: types::ListAgentSessionTurnItemsQuery,
    ) -> types::ListAgentSessionTurnItemsResponse {
        unimplemented!()
    }

    /// List vaults
    ///
    /// Lists vaults using ID-based pagination. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn list_vaults(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListVaultsQuery,
    ) -> types::ListVaultsResponse {
        unimplemented!()
    }

    /// Create a vault
    ///
    /// Creates a vault for the current project. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn create_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateVault,
    ) -> types::CreateVaultResponse {
        unimplemented!()
    }

    /// Delete a vault
    ///
    /// Deletes a vault and all its credentials. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn delete_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::DeleteVaultPath>,
    ) -> types::DeleteVaultResponse {
        unimplemented!()
    }

    /// Retrieve a vault
    ///
    /// Retrieves a vault by its ID. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn retrieve_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::RetrieveVaultPath>,
    ) -> types::RetrieveVaultResponse {
        unimplemented!()
    }

    /// Update a vault
    ///
    /// Updates the name or metadata of an active vault. Omitted fields remain unchanged. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn update_vault(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::UpdateVaultPath>,
        _body: types::UpdateVault,
    ) -> types::UpdateVaultResponse {
        unimplemented!()
    }

    /// List vault credentials
    ///
    /// Lists a vault's credentials using ID-based pagination without returning secret values. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn list_vault_credentials(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::ListVaultCredentialsPath>,
        _query: types::ListVaultCredentialsQuery,
    ) -> types::ListVaultCredentialsResponse {
        unimplemented!()
    }

    /// Create a vault credential
    ///
    /// Creates a vault credential. Secret values are write-only and are never returned. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn create_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _vault_id: axum::extract::Path<types::CreateVaultCredentialPath>,
        _body: types::CreateVaultCredential,
    ) -> types::CreateVaultCredentialResponse {
        unimplemented!()
    }

    /// Delete a vault credential
    ///
    /// Deletes a vault credential. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn delete_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::DeleteVaultCredentialPath>,
    ) -> types::DeleteVaultCredentialResponse {
        unimplemented!()
    }

    /// Retrieve a vault credential
    ///
    /// Retrieves vault credential metadata without returning secret values. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn retrieve_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RetrieveVaultCredentialPath>,
    ) -> types::RetrieveVaultCredentialResponse {
        unimplemented!()
    }

    /// Update a vault credential
    ///
    /// Updates credential metadata or rotates its write-only secret. See [vaults](https://developers.openai.com/api/docs/guides/agents-api/tools/vaults).
    async fn rotate_vault_credential(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _path: axum::extract::Path<types::RotateVaultCredentialPath>,
        _body: types::RotateVaultCredential,
    ) -> types::RotateVaultCredentialResponse {
        unimplemented!()
    }

    /// List Webhook Endpoints
    ///
    /// Returns webhook endpoints for the authenticated project in newest-first order.
    async fn list_webhook_endpoints(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _query: types::ListWebhookEndpointsQuery,
    ) -> types::ListWebhookEndpointsResponse {
        unimplemented!()
    }

    /// Create Webhook Endpoint
    ///
    /// Creates a webhook endpoint for the authenticated project.
    async fn create_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _body: types::CreateWebhookEndpoint,
    ) -> types::CreateWebhookEndpointResponse {
        unimplemented!()
    }

    /// Delete Webhook Endpoint
    ///
    /// Deletes a webhook endpoint for the authenticated project.
    async fn delete_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
    ) -> types::DeleteWebhookEndpointResponse {
        unimplemented!()
    }

    /// Retrieve Webhook Endpoint
    ///
    /// Retrieves a webhook endpoint for the authenticated project.
    async fn retrieve_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
    ) -> types::RetrieveWebhookEndpointResponse {
        unimplemented!()
    }

    /// Update Webhook Endpoint
    ///
    /// Updates a webhook endpoint for the authenticated project.
    async fn update_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
        _body: types::UpdateWebhookEndpoint,
    ) -> types::UpdateWebhookEndpointResponse {
        unimplemented!()
    }

    /// Rotate Webhook Endpoint Signing Secret
    ///
    /// Rotates the signing secret for a webhook endpoint in the authenticated project.
    async fn rotate_webhook_endpoint_signing_secret(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
        _body: types::RotateWebhookEndpointSigningSecret,
    ) -> types::RotateWebhookEndpointSigningSecretResponse {
        unimplemented!()
    }

    /// Test Webhook Endpoint
    ///
    /// Sends a sample event to a webhook endpoint for the authenticated project.
    async fn test_webhook_endpoint(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _webhook_endpoint_id: axum::extract::Path<String>,
        _body: types::TestWebhookEndpoint,
    ) -> types::TestWebhookEndpointResponse {
        unimplemented!()
    }

    /// List Webhook Event Types
    ///
    /// Returns webhook event types visible to the authenticated project.
    async fn list_webhook_event_types(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
    ) -> types::ListWebhookEventTypesResponse {
        unimplemented!()
    }

    /// Create a model response
    ///
    /// Creates a model response. Provide [text](https://developers.openai.com/api/docs/guides/text) or
    /// [image](https://developers.openai.com/api/docs/guides/images-vision) inputs to generate [text](https://developers.openai.com/api/docs/guides/text)
    /// or [JSON](https://developers.openai.com/api/docs/guides/structured-outputs) outputs. Have the model call
    /// your own [custom code](https://developers.openai.com/api/docs/guides/function-calling) or use built-in
    /// [tools](https://developers.openai.com/api/docs/guides/tools) like [web search](https://developers.openai.com/api/docs/guides/tools-web-search)
    /// or [file search](https://developers.openai.com/api/docs/guides/tools-file-search) to use your own data
    /// as input for the model's response.
    /// Request header: `openai-beta` (optional).
    async fn beta_create_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::BetaCreateResponseHeaders,
        _accept: types::Accept,
        _body: types::BetaCreateResponseRequestBody,
    ) -> types::BetaCreateResponseResponse {
        unimplemented!()
    }

    /// Delete a model response
    ///
    /// Deletes a model response with the given ID.
    /// Request header: `openai-beta` (optional).
    async fn beta_delete_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _headers: types::BetaDeleteResponseHeaders,
    ) -> types::BetaDeleteResponseResponse {
        unimplemented!()
    }

    /// Get a model response
    ///
    /// Retrieves a model response with the given ID.
    /// Request header: `openai-beta` (optional).
    async fn beta_get_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::BetaGetResponseQuery,
        _headers: types::BetaGetResponseHeaders,
        _accept: types::Accept,
    ) -> types::BetaGetResponseResponse {
        unimplemented!()
    }

    /// Cancel a response
    ///
    /// Cancels a model response with the given ID. Only responses created with
    /// the `background` parameter set to `true` can be cancelled.
    /// [Learn more](https://developers.openai.com/api/docs/guides/background).
    /// Request header: `openai-beta` (optional).
    async fn beta_cancel_response(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _headers: types::BetaCancelResponseHeaders,
    ) -> types::BetaCancelResponseResponse {
        unimplemented!()
    }

    /// Compact conversation
    ///
    /// Compact a conversation. Returns a compacted response object.
    ///
    /// Learn when and how to compact long-running conversations in the [conversation state guide](https://developers.openai.com/api/docs/guides/conversation-state#managing-the-context-window). For ZDR-compatible compaction details, see [Compaction (advanced)](https://developers.openai.com/api/docs/guides/conversation-state#compaction-advanced).
    /// Request header: `openai-beta` (optional).
    async fn beta_compactconversation(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::BetaCompactconversationHeaders,
        _body: types::BetaCompactconversation,
    ) -> types::BetaCompactconversationResponse {
        unimplemented!()
    }

    /// List input items
    ///
    /// Returns a list of input items for a given response.
    /// Request header: `openai-beta` (optional).
    async fn beta_list_input_items(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _response_id: axum::extract::Path<String>,
        _query: types::BetaListInputItemsQuery,
        _headers: types::BetaListInputItemsHeaders,
    ) -> types::BetaListInputItemsResponse {
        unimplemented!()
    }

    /// Get input token counts
    ///
    /// Returns input token counts of the request.
    ///
    /// Returns an object with `object` set to `response.input_tokens` and an `input_tokens` count.
    /// Request header: `openai-beta` (optional).
    async fn beta_getinputtokencounts(
        _state: State<Self::State>,
        _authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>,
        _headers: types::BetaGetinputtokencountsHeaders,
        _body: types::BetaGetinputtokencounts,
    ) -> types::BetaGetinputtokencountsResponse {
        unimplemented!()
    }
}

/// Accept the fixed bearer token for this local example.
async fn authorize(
    _: (),
    required: Vec<types::CredentialRequirement>,
) -> Result<(), types::AuthorizationError> {
    if required.iter().all(|requirement| {
        matches!(&requirement.credential, types::Credential::Bearer(token) if token == DEMO_TOKEN)
    }) {
        Ok(())
    } else {
        Err(types::AuthorizationError::Unauthorized)
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3004").await?;
    axum::serve(listener, open_ai_api::router::<Stub>((), authorize)).await
}

#[cfg(test)]
mod tests {
    use super::{
        DEMO_TOKEN, Stub, authorize, open_ai_api,
        types::{CreateVoiceMultipart, CreateVoiceMultipartTypeValue},
    };
    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{
            Method, Request, StatusCode,
            header::{AUTHORIZATION, CONTENT_TYPE},
        },
        routing::post,
    };
    use mime::MULTIPART_FORM_DATA;
    use serde_json::{Value, from_slice, json};
    use tower::ServiceExt;

    // Scenario: Request GET /models without credentials and then with the demo bearer token.
    // Guarantees: The unauthenticated request returns 401. The authorized handler returns 200 and an empty model list.
    #[tokio::test]
    async fn serves_the_model_list_after_authorization() {
        let app = open_ai_api::router::<Stub>((), authorize);
        let request = Request::builder()
            .method(Method::GET)
            .uri("/models")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let request = Request::builder()
            .method(Method::GET)
            .uri("/models")
            .header(AUTHORIZATION, format!("Bearer {DEMO_TOKEN}"))
            .body(Body::empty())
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(
            from_slice::<Value>(&body).unwrap(),
            json!({"object": "list", "data": []})
        );
    }

    // Scenario: Send a multipart voice prompt through a test route that uses the generated extractor.
    // Guarantees: The handler receives the prompt variant, name, and prompt text and returns 204.
    #[tokio::test]
    async fn passes_a_multipart_voice_prompt_to_the_handler() {
        let app = Router::new().route(
            "/audio/voices",
            post(|voice: CreateVoiceMultipart| async move {
                assert_eq!(voice.type_, Some(CreateVoiceMultipartTypeValue::Prompt));
                assert_eq!(voice.name, "Demo voice");
                assert_eq!(voice.prompt.as_deref(), Some("Speak clearly and warmly."));
                StatusCode::NO_CONTENT
            }),
        );
        let request = Request::builder()
            .method(Method::POST)
            .uri("/audio/voices")
            .header(CONTENT_TYPE, format!("{MULTIPART_FORM_DATA}; boundary=voice-test"))
            .body(Body::from(concat!(
                "--voice-test\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nprompt\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nDemo voice\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"prompt\"\r\n\r\n",
                "Speak clearly and warmly.\r\n--voice-test--\r\n",
            )))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    // Scenario: Send an authorized multipart voice prompt without a name to the generated router.
    // Guarantees: The body extractor returns 400 before the voice handler runs.
    #[tokio::test]
    async fn rejects_a_multipart_voice_without_a_name() {
        let app = open_ai_api::router::<Stub>((), authorize);
        let request = Request::builder()
            .method(Method::POST)
            .uri("/audio/voices")
            .header(AUTHORIZATION, format!("Bearer {DEMO_TOKEN}"))
            .header(
                CONTENT_TYPE,
                format!("{MULTIPART_FORM_DATA}; boundary=voice-test"),
            )
            .body(Body::from(concat!(
                "--voice-test\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nprompt\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"prompt\"\r\n\r\n",
                "Speak clearly.\r\n--voice-test--\r\n",
            )))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    // Scenario: Send a multipart request with type=prompt and a consent ID in place of a prompt.
    // Guarantees: The expected rejection is 400 once the extractor enforces the prompt variant's required fields.
    #[tokio::test]
    #[ignore = "the imported multipart model makes prompt optional across variants"]
    async fn rejects_a_voice_prompt_with_consent_instead_of_a_prompt() {
        let app = Router::new().route(
            "/audio/voices",
            post(|_: CreateVoiceMultipart| async { StatusCode::NO_CONTENT }),
        );
        let request = Request::builder()
            .method(Method::POST)
            .uri("/audio/voices")
            .header(CONTENT_TYPE, format!("{MULTIPART_FORM_DATA}; boundary=voice-test"))
            .body(Body::from(concat!(
                "--voice-test\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nprompt\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nDemo voice\r\n",
                "--voice-test\r\nContent-Disposition: form-data; name=\"consent\"\r\n\r\ncons_123\r\n",
                "--voice-test--\r\n",
            )))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn discriminated_unions_dispatch_on_their_tag() {
        use super::open_ai_api::types::ChatCompletionRequestAssistantMessageContentPart as Part;

        let text: Part = serde_json::from_str(r#"{"type":"text","text":"hi"}"#).unwrap();
        assert!(matches!(
            text,
            Part::ChatCompletionRequestMessageContentPartText(_)
        ));
        let refusal: Part = serde_json::from_str(r#"{"type":"refusal","refusal":"no"}"#).unwrap();
        assert!(matches!(
            refusal,
            Part::ChatCompletionRequestMessageContentPartRefusal(_)
        ));

        let unknown = serde_json::from_str::<Part>(r#"{"type":"audio"}"#).unwrap_err();
        assert!(
            unknown
                .to_string()
                .contains(r#"unknown value "audio" for discriminator type"#)
        );
        let missing = serde_json::from_str::<Part>(r#"{"text":"hi"}"#).unwrap_err();
        assert!(
            missing
                .to_string()
                .contains("missing string discriminator type")
        );
        // The selected variant reports its own failure instead of "matches no oneOf variant".
        let invalid = serde_json::from_str::<Part>(r#"{"type":"text"}"#).unwrap_err();
        assert!(invalid.to_string().contains("text"), "{invalid}");
        assert!(!invalid.to_string().contains("oneOf"));
    }
}
