import { signal, Text, View } from "nsh";
import {
  Questionnaire,
  QuestionnaireActions,
  QuestionnaireChoice,
  QuestionnaireChoices,
  QuestionnaireDescription,
  QuestionnaireError,
  QuestionnaireInput,
  QuestionnaireItem,
  QuestionnaireNext,
  QuestionnairePrevious,
  QuestionnaireProgress,
  QuestionnaireSkip,
  QuestionnaireSubmit,
  QuestionnaireTitle,
} from "nsh-shadcn";

export function QuestionnaireExample() {
  const saved = signal("");
  return (
    <View class="max-w-md gap-4">
      <Questionnaire
        shortcuts="letters"
        onSubmit={(e) => saved.set(e.answers.map((a) => `${a.name}: ${a.values.join(", ") || a.status}`).join(" · "))}
      >
        <QuestionnaireProgress />
        <QuestionnaireItem name="direction" required>
          <QuestionnaireTitle text="What should the agent build next?" />
          <QuestionnaireDescription text="Choose a direction or describe another task." />
          <QuestionnaireChoices>
            <QuestionnaireChoice value="tool-calls" label="Tool call timeline" />
            <QuestionnaireChoice value="approvals" label="Approval checkpoints" />
            <QuestionnaireInput accessibilityLabel="Another feature" placeholder="Describe another feature…" />
          </QuestionnaireChoices>
          <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireItem name="signals" multiple>
          <QuestionnaireTitle text="What should every progress update include?" />
          <QuestionnaireChoices>
            <QuestionnaireChoice value="progress" label="Progress" />
            <QuestionnaireChoice value="risks" label="Risks" />
          </QuestionnaireChoices>
          <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireActions>
          <QuestionnairePrevious />
          <QuestionnaireSkip />
          <QuestionnaireNext />
          <QuestionnaireSubmit label="Save plan" />
        </QuestionnaireActions>
      </Questionnaire>
      <Text class="text-sm text-muted-foreground">{saved()}</Text>
    </View>
  );
}
